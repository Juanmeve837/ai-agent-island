// Ventana de la isla. La lógica de estados vive en Rust (island.rs); aquí solo se pinta.
type Status = "idle" | "working" | "blocked" | "done" | "unknown";
interface Row { pane_id: string; agent: string; status: Status; title: string; folder: string; since_ms: number; focused: boolean }
interface Transition { kind: "blocked" | "done"; pane_id: string }
interface Ui { online: boolean; rows: Row[]; summary: string; attention: boolean; transitions: Transition[] }

const T = (window as any).__TAURI__;
const logErr = (e: unknown) => T.core.invoke("log", { msg: String((e as any)?.reason ?? (e as any)?.message ?? e) });
window.addEventListener("error", logErr);
window.addEventListener("unhandledrejection", logErr);
const win = T.window.getCurrentWindow();
const { PhysicalSize, PhysicalPosition } = T.dpi;

const island = document.getElementById("island")!;
const summaryEl = document.getElementById("summary")!;
const rowsEl = document.getElementById("rows")!;
const pinEl = document.getElementById("pin")!;

const STATUS_ES: Record<Status, string> = { idle: "listo", working: "trabajando", blocked: "espera", done: "terminado", unknown: "desconocido" };
const ANIM_MS = 300;
const OPEN_W = 420;
const PILL_MAX_W = 340; // = max-width de #island plegada en style.css

let ui: Ui = { online: false, rows: [], summary: "Conectando…", attention: false, transitions: [] };
let hover = false;
let flash: { text: string; until: number } | null = null;
let autoHide = false;
try { autoHide = localStorage.getItem("autoHide") === "1"; } catch {}

let peekUntil = 0; // auto-expansión breve al pasar a blocked

// Color por agente, fijado la primera vez que aparece: arranque aleatorio y saltos de ángulo dorado
// (137,5°) para que agentes seguidos nunca salgan con tonos parecidos.
const colors = new Map<string, string>();
const hue0 = Math.random() * 360;
const colorOf = (id: string) => {
  if (!colors.has(id)) colors.set(id, `hsl(${Math.round((hue0 + colors.size * 137.5) % 360)} 75% 65%)`);
  return colors.get(id)!;
};

// Agente de Herdr -> icono monocromo de lobehub en ui/icons. Sin icono propio: la mascota de Claude Code.
const ICONS: Record<string, string> = {
  claude: "claudecode", codex: "codex", copilot: "githubcopilot", cursor: "cursor", qwen: "qwen", kimi: "kimi",
  grok: "grok", devin: "devin", hermes: "hermesagent", kilo: "kilocode", opencode: "opencode",
  antigravity_cli: "antigravity", qodercli: "qoder", mastracode: "mastra",
};
function iconUrl(r: Row): string {
  const name = ICONS[r.agent] ?? "claudecode";
  // Esperando respuesta: la mascota de Claude abre los ojos (círculos en vez de rayitas).
  return `url(icons/${name === "claudecode" && r.status === "blocked" ? "claudecode-awake" : name}.svg)`;
}

// Filas por pane_id: se reutilizan para no reiniciar las animaciones en cada evento.
const rowEls = new Map<string, HTMLLIElement>();
function renderRows() {
  const seen = new Set<string>();
  for (const r of ui.rows) {
    seen.add(r.pane_id);
    let li = rowEls.get(r.pane_id);
    if (!li) {
      li = document.createElement("li");
      li.innerHTML = `<span class="mascot"><span class="z">z</span><span class="z">z</span><span class="dot"></span></span><span class="title"></span>`;
      const m = li.querySelector<HTMLElement>(".mascot")!;
      m.style.setProperty("--c", colorOf(r.pane_id));
      m.style.animationDelay = `-${(Math.random() * 2).toFixed(2)}s`; // que no salten todos a la vez
      const id = r.pane_id;
      li.onclick = () => T.core.invoke("focus_agent", { paneId: id }).catch(console.error);
      rowEls.set(id, li);
    }
    li.className = `s-${r.status}`;
    li.title = `${r.agent} · ${STATUS_ES[r.status]} · ${r.folder}`; // detalle solo en el tooltip
    li.querySelector<HTMLElement>(".mascot")!.style.setProperty("--icon", iconUrl(r));
    li.querySelector(".title")!.textContent = r.title || r.agent;
    rowsEl.appendChild(li); // appendChild de un nodo existente lo mueve: mantiene el orden de urgencia
  }
  for (const [id, li] of rowEls) if (!seen.has(id)) { li.remove(); rowEls.delete(id); }
}

type View = "open" | "pill" | "hidden";
let view: View | null = null;
let shrinkTimer = 0;

function currentView(): View {
  if (hover || peekUntil > Date.now()) return "open";
  if (ui.attention || (flash && flash.until > Date.now())) return "pill"; // blocked: píldora ámbar, nunca oculta
  return autoHide ? "hidden" : "pill";
}

async function placeWindow(w: number, h: number) {
  const m = await T.window.currentMonitor();
  if (!m) return;
  // En físico: con LogicalPosition la escala se aplicaba dos veces en pantallas al 200 %.
  const s = m.scaleFactor;
  const pw = Math.ceil(w * s);
  await win.setSize(new PhysicalSize(pw, Math.ceil(h * s)));
  await win.setPosition(new PhysicalPosition(Math.round(m.position.x + (m.size.width - pw) / 2), m.position.y));
}

function targetSize(v: View): [number, number] {
  if (v === "hidden") return [300, 6]; // franja caliente pegada al borde superior
  const r = island.getBoundingClientRect();
  return v === "open" ? [OPEN_W, r.height + 22] : [r.width + 24, r.height + 22];
}

let shown = false;
function apply() {
  // Herdr apagado: ventana oculta del todo, sin franja ni hover; vuelve sola cuando Herdr responde.
  if (!ui.online) {
    if (shown) { shown = false; hover = false; peekUntil = 0; view = null; win.hide(); }
    return;
  }
  if (!shown) { shown = true; win.show(); }
  const showFlash = flash && flash.until > Date.now() && !ui.attention;
  const text = showFlash ? flash!.text : ui.summary;
  const textChanged = summaryEl.textContent !== text;
  summaryEl.textContent = text;
  island.classList.toggle("offline", !ui.online);
  island.classList.toggle("attention", ui.attention);
  island.classList.toggle("busy", ui.rows.some(r => r.status === "working"));
  pinEl.classList.toggle("on", !autoHide);
  pinEl.title = autoHide ? "Auto-ocultar (clic: siempre visible)" : "Siempre visible (clic: auto-ocultar)";

  const v = currentView();
  const changed = v !== view;
  view = v;
  island.classList.toggle("open", v === "open");
  island.classList.toggle("hidden", v === "hidden");
  if (!changed && v === "pill" && textChanged) {
    // Mismo estado plegado con otro texto: ancho máximo ya, ajuste fino cuando acabe la transición de ancho.
    clearTimeout(shrinkTimer);
    placeWindow(PILL_MAX_W + 24, island.getBoundingClientRect().height + 22);
    shrinkTimer = window.setTimeout(() => view === "pill" && placeWindow(...targetSize("pill")), ANIM_MS);
    return;
  }
  if (!changed && v !== "open") return;

  // Crecer antes de animar; encoger después de la animación, para no recortarla.
  clearTimeout(shrinkTimer);
  if (v === "open") {
    placeWindow(OPEN_W, Math.max(60, 38 + ui.rows.length * 30 + 30));
    shrinkTimer = window.setTimeout(() => view === "open" && placeWindow(...targetSize("open")), ANIM_MS);
  } else {
    shrinkTimer = window.setTimeout(() => view === v && placeWindow(...targetSize(v)), ANIM_MS);
  }
}

function onUi(next: Ui) {
  ui = next;
  for (const t of next.transitions) {
    if (t.kind === "blocked") {
      peekUntil = Date.now() + 4000;
      setTimeout(apply, 4100); // vuelve a la píldora, que sigue latiendo en ámbar
    }
    if (t.kind === "done") {
      const row = next.rows.find(r => r.pane_id === t.pane_id);
      flash = { text: `✓ ${row?.title || row?.agent || "Terminado"}`, until: Date.now() + 2600 };
      island.classList.remove("bounce");
      void island.offsetWidth; // reinicia la animación
      island.classList.add("bounce");
      // Con un temporizador y no con animationend: con reduced-motion no hay animación y el verde se quedaba fijo.
      setTimeout(() => { island.classList.remove("bounce"); apply(); }, 2700);
    }
  }
  renderRows();
  apply();
}

let leaveTimer = 0;
const leave = () => { clearTimeout(leaveTimer); leaveTimer = window.setTimeout(() => { hover = false; apply(); }, 350); };
document.documentElement.addEventListener("mouseenter", () => { clearTimeout(leaveTimer); hover = true; apply(); });
document.documentElement.addEventListener("mouseleave", leave);

// Respaldo: WebView2 en una ventana que no se activa no siempre envía mouseleave.
setInterval(async () => {
  if (!hover) return;
  const [c, p, s] = await Promise.all([T.window.cursorPosition(), win.outerPosition(), win.outerSize()]);
  if (c.x < p.x || c.y < p.y || c.x >= p.x + s.width || c.y >= p.y + s.height) leave();
}, 400);

pinEl.addEventListener("click", e => {
  e.stopPropagation();
  autoHide = !autoHide;
  if (!isDemo) try { localStorage.setItem("autoHide", autoHide ? "1" : "0"); } catch {}
  apply();
});

let isDemo = false;
T.core.invoke("demo").then((d: boolean) => { isDemo = d; if (d) { autoHide = false; apply(); } });

T.event.listen("island", (e: { payload: Ui }) => onUi(e.payload));
T.core.invoke("current").then((u: Ui | null) => u && onUi(u));
apply();
