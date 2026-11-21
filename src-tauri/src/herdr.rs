//! E/S con Herdr por su named pipe (`\\.\pipe\<HERDR_SOCKET_PATH>`). JSON de una línea por mensaje.
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::mpsc::Sender;

fn pipe_path() -> String {
    let sock = std::env::var("HERDR_SOCKET_PATH").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("herdr").join("herdr.sock")
    });
    format!(r"\\.\pipe\{}", sock.display())
}

fn open() -> std::io::Result<File> {
    OpenOptions::new().read(true).write(true).open(pipe_path())
}

/// Una petición y su respuesta. Herdr cierra la conexión tras responder, así que abre una por petición.
pub fn request(method: &str, params: serde_json::Value) -> std::io::Result<String> {
    let mut f = open()?;
    let msg = serde_json::json!({ "id": "island", "method": method, "params": params });
    f.write_all(format!("{msg}\n").as_bytes())?;
    let mut line = String::new();
    if BufReader::new(f).read_line(&mut line)? == 0 {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    Ok(line)
}

/// Abre una conexión de suscripción y avisa por `tx` con cada evento. Termina al cerrarse
/// el pipe o cuando `alive()` devuelve false tras un evento.
/// shortcut: una suscripción obsoleta sigue abierta hasta su siguiente evento; si molesta, usar E/S overlapped y cancelarla.
/// Envía `true` por evento y `false` si la suscripción vigente se cierra.
pub fn subscribe(pane_ids: Vec<String>, tx: Sender<bool>, alive: impl Fn() -> bool + Send + 'static) -> std::io::Result<()> {
    let mut f = open()?;
    let mut subs = vec![
        serde_json::json!({"type": "pane.created"}),
        serde_json::json!({"type": "pane.closed"}),
        serde_json::json!({"type": "pane.exited"}),
        serde_json::json!({"type": "pane.agent_detected"}),
        serde_json::json!({"type": "pane.updated"}),
    ];
    subs.extend(pane_ids.iter().map(|p| serde_json::json!({"type": "pane.agent_status_changed", "pane_id": p})));
    let msg = serde_json::json!({"id": "island-sub", "method": "events.subscribe", "params": {"subscriptions": subs}});
    f.write_all(format!("{msg}\n").as_bytes())?;
    std::thread::spawn(move || {
        for line in BufReader::new(f).lines() {
            if line.is_err() || !alive() || tx.send(true).is_err() {
                break;
            }
        }
        if alive() {
            let _ = tx.send(false); // se cerró la suscripción vigente: hay que renovarla
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    /// Necesita Herdr en marcha: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn live_snapshot() {
        for _ in 0..2 {
            let r = super::request("session.snapshot", serde_json::json!({})).expect("petición");
            assert!(crate::island::parse_snapshot(&r).is_ok(), "{}", &r[..r.len().min(300)]);
        }
    }
}
