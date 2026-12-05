# AI Agent Island

**Una Dynamic Island para Windows 11 que muestra tus agentes de código en vivo.** Una pequeña píldora negra
arriba de la pantalla te dice de un vistazo qué agentes trabajan, cuáles te esperan y cuáles acaban de terminar,
sin tener que saltar de terminal en terminal.

[Read in English](README.md)

<p align="center"><img src="docs/demo.gif" alt="Demo de AI Agent Island" width="600"></p>

> **Requiere [Herdr](https://herdr.dev)** (probado con 0.9.5). AI Agent Island lee los agentes que gestiona Herdr
> (Claude Code, Codex, Copilot, Cursor, opencode, Qwen, Kimi, Grok…). Sin Herdr en marcha la isla queda oculta del todo (ni el ratón la activa) y vuelve sola cuando Herdr arranca.

## Funciones

- **Siempre a la vista, nunca estorba:** sin bordes, siempre encima, fuera de la barra de tareas y sin robar el foco.
- **Plegada:** recuento por estado (`2 ⚙ · 1 ✋ · 1 ✓`) o, si un agente te necesita, su nombre.
- **Al pasar el ratón se expande:** una fila por agente con su icono en un color aleatorio y un punto de estado.
- **Mascotas vivas:** saltan si trabajan, abren los ojos y se balancean si te esperan, celebran al terminar y
  duermen (`z z`) si están listas.
- **Reacciona a los cambios:** si un agente pasa a *blocked*, la isla se abre un momento y late en ámbar hasta que
  respondes; si pasa a *done*, da un rebote verde corto.
- **Clic en una fila** para ir a ese agente en Herdr.
- **📌 Auto-ocultar:** se esconde como una barra de tareas automática y baja al tocar el borde superior con el ratón.
  Aun así aparece sola si un agente queda en espera o termina.
- **Solo lectura:** nunca aprueba permisos ni envía prompts a tus agentes.
- **En vivo:** se suscribe a los eventos de estado de Herdr por su pipe local.

## Instalación

Windows 11 (WebView2 ya viene incluido). En PowerShell:

```powershell
irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1 | iex
```

Descarga la última versión, comprueba su SHA-256, la instala en `%LOCALAPPDATA%\Programs\AI Agent Island`,
crea un acceso directo en el menú Inicio y la arranca.

Arrancar con Windows, o desinstalar:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Autostart
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Juanmeve837/ai-agent-island/main/install.ps1))) -Uninstall
```

También puedes descargar `ai-agent-island-x64.exe` desde [Releases](https://github.com/Juanmeve837/ai-agent-island/releases);
es un único ejecutable portátil.

**Pruébala sin Herdr:** `ai-agent-island-x64.exe --demo` reproduce una demostración con agentes ficticios (la del GIF).

## Compilar desde el código

Requisitos: [Rust](https://rustup.rs) (stable, MSVC), [Node.js](https://nodejs.org) 20+ y
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con "Desarrollo de escritorio con C++".

```powershell
git clone https://github.com/Juanmeve837/ai-agent-island
cd ai-agent-island
npm install
npm run dev      # ejecutarla
npm test         # tests de la lógica de transiciones
npm run build    # exe de release en src-tauri/target/release
```

## Licencia

[MIT](LICENSE) © Juanmeve837. Los iconos de los agentes vienen de [lobe-icons](https://github.com/lobehub/lobe-icons) (MIT);
los logos son marcas de sus dueños. Ver [NOTICE.md](NOTICE.md). Sin relación con Herdr ni con los fabricantes de los agentes.
