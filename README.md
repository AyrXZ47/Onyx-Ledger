# 🖤 Onyx Ledger

Motor contable **local-first**, privado y ultrarrápido, escrito en Rust y compilado a WebAssembly. Vive como un plugin nativo de Obsidian: tus finanzas viven en tus archivos, sincronizadas con tus propias herramientas (Syncthing, etc.). **Cero servidores, cero nube, cero costos.**

> *Paz mental financiera, nativa y sin telemetría.*

---

## 📖 ¿Qué es?

Onyx Ledger es un motor de contabilidad de **doble entrada** con presupuesto de **base cero (ZBB)** que se ejecuta a velocidad casi nativa dentro de Obsidian gracias a WebAssembly.

La idea nace del vacío dejado por herramientas como Actual Budget: son potentes pero exigen alojar un servidor para siempre. Onyx Ledger invierte el modelo — el motor entero corre en tu máquina, y la sincronización se delega a tu propia infraestructura P2P (Syncthing, Git, etc.).

## 🧠 Arquitectura

| Capa | Tecnología | Rol |
|---|---|---|
| **Núcleo** | Rust → WASM (`wasm-bindgen`, `serde`) | Contabilidad de doble entrada, validación de transacciones, presupuestos, workspaces |
| **Puente** | `onyx-core` (paquete npm generado por wasm-pack) | Expone las funciones del motor al plugin |
| **Fase 1 (actual)** | Plugin Obsidian: Svelte 5 + TypeScript + esbuild | Interfaz dentro del ecosistema cerrado del usuario |
| **Fase 2 (futuro)** | App standalone con Tauri | El mismo núcleo Rust empaquetado para distribución comercial |

### Flujo del WASM

- El build de esbuild incrusta `onyx_core_bg.wasm` como **base64** dentro de `main.js`.
- En runtime, la app lo decodifica (`Uint8Array.from(atob(...))`) y llama `init({ module_or_path })` de wasm-bindgen.
- Esto requiere el **target `web`** de wasm-pack (el target `bundler` de wasm-bindgen ≥0.2.94 emite glue ESM auto-iniciante sin `init()` y rompe el build).

### Estado actual del motor

- Estado **en memoria** (thread-local `RefCell<Option<Workspace>>`), **no persistido todavía**.
- Un solo workspace a la vez.
- Exporta las funciones de núcleo: `init_system`, `create_workspace`, `validate_and_add_transaction`, y las clases `Account`, `Entry`, `Ledger`, `Transaction`, `Workspace`, `WorkspaceType`.

## 🛠️ Requisitos

- **Rust** con el target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)
- **wasm-pack** (0.15.0 o similar)
- **Node.js** ≥ 22
- **pnpm**

En Nix:

```bash
nix profile install nixpkgs#rustup nixpkgs#wasm-pack
rustup default stable
rustup target add wasm32-unknown-unknown
```

> ⚠️ En Nix, `node` puede venir de un shim de opencode/headroom que rompe pnpm. Si `pnpm` falla con `ERR_MODULE_NOT_FOUND` de `hook-shim/handler.js`, instala Node real (`nix profile install nixpkgs#nodejs_24`) y ejecuta pnpm con `NODE_OPTIONS=` despejado.

## 🏗️ Compilar desde cero

```bash
# 1. Núcleo Rust → WASM + paquete npm (src-rust/pkg/)
#    --target web es OBLIGATORIO (ver Arquitectura).
wasm-pack build src-rust/ --target web

# 2. Resolver pnpm-workspace.yaml antes del primer install:
#    allowBuilds: esbuild: true / svelte-preprocess: true

# 3. Instalar y compilar el plugin
pnpm --dir obsidian-plugin install
pnpm --dir obsidian-plugin run build     # producción
pnpm --dir obsidian-plugin run dev       # watch mode
```

Resultado en `obsidian-plugin/`: `main.js` + `styles.css` + `manifest.json`.

> ⚠️ `src-rust/pkg/` debe existir **antes** del `pnpm install` (el plugin depende de `onyx-core` vía `link:../src-rust/pkg`).

## 📦 Instalación en Obsidian

```bash
mkdir -p "<ruta-de-tu-vault>/.obsidian/plugins/onyx-ledger"
cp obsidian-plugin/main.js obsidian-plugin/styles.css obsidian-plugin/manifest.json "<ruta-de-tu-vault>/.obsidian/plugins/onyx-ledger/"
```

Luego en Obsidian: **Ajustes → Community plugins** → activa *community plugins* → *Installed plugins* → activa **Onyx Ledger**.

### Uso

- Paleta de comandos (`Ctrl/Cmd+P`) → **"Abrir Panel de Onyx"**.
- Funciona en móvil y escritorio (`isDesktopOnly: false`).

## 📁 Estructura del repo

```
├── src-rust/           # Núcleo en Rust → WASM (onyx-core)
│   └── pkg/            # Generado por wasm-pack (NO editar a mano)
├── obsidian-plugin/    # Plugin Obsidian (Svelte 5 + TS + esbuild)
│   └── src/            # main.ts, OnyxView.ts, App.svelte
├── src/                # Prototipo/área de pruebas (usa APIs obsoletas en español)
├── hardware/ kicad/    # Diseños de hardware (CERN-OHL-P v2)
└── docs/               # Documentación y media (CC BY 4.0)
```

## 🔄 Ciclo de desarrollo

Cada cambio en `src-rust/src/lib.rs` requiere repetir `wasm-pack build src-rust/ --target web` — el plugin no recoge exportaciones WASM nuevas sin ello. Luego `pnpm --dir obsidian-plugin run build`.

## 🗺️ Roadmap

**Fase 1 — Plugin Obsidian (actual)**
- [x] Entorno de compilación Rust → WASM
- [x] Plugin que carga e inicializa el módulo WASM
- [ ] Persistencia local (SQLite o archivos estructurados)
- [ ] Lectura/escritura de datos desde el entorno WASM
- [ ] Interfaz completa (componentes web estándar)
- [ ] Lógica de presupuesto de base cero (ZBB) en el núcleo

**Fase 2 — App standalone**
- Mismo núcleo Rust empaquetado con Tauri para escritorio y tiendas de aplicaciones.
- Perfiles personal / freelance / empresa (y a futuro, gobiernos).
- Modelo de negocio: suscripción anual (~$12 USD) con E2EE intacto — el servidor solo alojaría bloques cifrados, jamás tu información financiera.

## 📜 Licencias

* **Código fuente (`/src`, `/scripts`):** Apache 2.0 — [`LICENSE-SOFTWARE`](LICENSE-SOFTWARE).
* **Diseños de hardware (`/hardware`, `/kicad`):** CERN-OHL-P v2 — [`LICENSE-HARDWARE`](LICENSE-HARDWARE).
* **Documentación y media (`/docs`):** CC BY 4.0 — [`LICENSE-MEDIA`](LICENSE-MEDIA).
