mod demo;
pub mod herdr;
pub mod island;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

type Last = Mutex<Option<island::Ui>>;

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Último estado, para cuando la ventana carga después del primer evento.
#[tauri::command]
fn current(last: tauri::State<Last>) -> Option<island::Ui> {
    last.lock().unwrap().clone()
}

/// Solo lectura + ir al agente: es el único comando que la isla envía a Herdr.
#[tauri::command]
fn focus_agent(pane_id: String) -> Result<(), String> {
    let resp = herdr::request("agent.focus", serde_json::json!({ "target": pane_id })).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&resp).map_err(|e| e.to_string())?;
    match v.get("error") { Some(e) => Err(e.to_string()), None => Ok(()) }
}

/// La ventana arranca siempre visible en `--demo`, sin tocar la preferencia guardada.
#[tauri::command]
fn demo() -> bool {
    std::env::args().any(|a| a == "--demo")
}

/// Errores de la ventana, a stderr.
#[tauri::command]
fn log(msg: String) {
    eprintln!("[ui] {msg}");
}

fn publish(app: &AppHandle, ui: island::Ui) {
    let _ = app.emit("island", &ui);
    *app.state::<Last>().lock().unwrap() = Some(ui);
}

fn watch(app: AppHandle) {
    let mut model = island::Model::default();
    let generation = Arc::new(AtomicU64::new(0));
    let (tx, rx) = mpsc::channel();
    let mut panes: Option<Vec<String>> = None; // None = sin suscripción activa
    loop {
        let snap = herdr::request("session.snapshot", serde_json::json!({}))
            .map_err(|e| e.to_string())
            .and_then(|s| island::parse_snapshot(&s));
        let ids = snap.as_ref().ok().map(|v| {
            let mut ids: Vec<String> = v.iter().map(|a| a.pane_id.clone()).collect();
            ids.sort();
            ids
        });
        publish(&app, model.update(snap, now_ms()));
        let Some(ids) = ids else {
            // Herdr apagado: reintenta y vuelve a suscribirse al reconectar.
            panes = None;
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        if panes.as_ref() != Some(&ids) {
            let mine = generation.fetch_add(1, Ordering::SeqCst) + 1;
            let g = generation.clone();
            let ok = herdr::subscribe(ids.clone(), tx.clone(), move || g.load(Ordering::SeqCst) == mine).is_ok();
            panes = ok.then_some(ids);
        }
        // Evento de Herdr o, como red de seguridad, cada 5 s.
        let mut msgs: Vec<bool> = rx.recv_timeout(Duration::from_secs(5)).into_iter().collect();
        std::thread::sleep(Duration::from_millis(40)); // agrupa ráfagas de eventos
        msgs.extend(rx.try_iter());
        if msgs.contains(&false) {
            panes = None;
            std::thread::sleep(Duration::from_millis(500)); // sin bucle caliente si Herdr la cierra en seco
        }
    }
}

fn play_demo(app: AppHandle) {
    let mut model = island::Model::default();
    loop {
        let start = now_ms();
        for (at, agents) in demo::script() {
            std::thread::sleep(Duration::from_millis((start + at).saturating_sub(now_ms())));
            publish(&app, model.update(Ok(agents), now_ms()));
        }
        std::thread::sleep(Duration::from_millis((start + demo::LOOP_MS).saturating_sub(now_ms())));
    }
}

#[cfg(windows)]
fn no_activate(win: &tauri::WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    if let Ok(hwnd) = win.hwnd() {
        let h = hwnd.0 as _;
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize);
        }
    }
}

pub fn run() {
    // Por si el .exe se compila sin el manifiesto de Tauri (sin rc.exe): sin dpiAware, Windows escala las coordenadas.
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
    tauri::Builder::default()
        .manage(Last::default())
        .invoke_handler(tauri::generate_handler![current, focus_agent, log, demo])
        .setup(|app| {
            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("island") {
                no_activate(&win);
            }
            let handle = app.handle().clone();
            if demo() {
                std::thread::spawn(move || play_demo(handle));
            } else {
                std::thread::spawn(move || watch(handle));
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar AI Agent Island");
}
