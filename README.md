# ZONE

One-click file organizer for Windows, written in Rust and wrapped in a small
Tauri + React desktop window. Free, open source, MIT licensed.

Pick a folder, press **Sort Files** — ZONE creates folders by type
(Images, Videos, Audio, Documents, Archives, Programs, Code) and moves
every file into its place. Unknown files are left untouched. Nothing is
ever deleted or overwritten (name collisions get a `(1)`, `(2)` suffix).

## Download (Windows x64)

Ready-to-install builds are attached to the latest GitHub release:

- **Installer (recommended):** [ZONE_1.0.0_x64-setup.exe](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64-setup.exe)
- **MSI:** [ZONE_1.0.0_x64_en-US.msi](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64_en-US.msi)
- **Portable:** [ZONE.exe](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE.exe)
- All releases: <https://github.com/Alpha-xTeam/ZONE/releases>

The builds are unsigned, so Windows SmartScreen may show a warning on first launch.

## Project layout

```
ZONE/
├── zone-app/    ← the desktop app: Tauri 2 (Rust backend) + React frontend
│   ├── src/         React UI (App.jsx, styles.css)
│   └── src-tauri/   Rust side: sort engine + Tauri commands
├── app/         standalone Rust version (egui GUI + CLI, no webview needed)
├── LICENSE      MIT
└── README.md
```

## Run / build the Tauri app (recommended)

```powershell
cd zone-app
npm install
npm run tauri dev     # develop with hot reload
npm run tauri build   # produces the installer + portable exe
```

The built app lands in `zone-app/src-tauri/target/release/`
(`ZONE.exe`, installers and MSI in `bundle/`).

> Note: build with the MSVC toolchain
> (`rustup default stable-x86_64-pc-windows-msvc`). The GNU toolchain on
> Windows needs `dlltool.exe` (MinGW) for some crates.

### Frontend-only development

```powershell
cd zone-app
npm run dev    # UI at http://localhost:1420 (Tauri APIs are guarded; backend simulated)
```

Without Tauri, the UI runs a small in-browser demo that mirrors the Rust
engine, so the interface can be previewed without compiling Rust.

## Standalone Rust app (no Node.js needed)

```powershell
cd app
cargo build --release
target\release\zone.exe                              # egui GUI
target\release\zone.exe sort C:\Downloads --dry-run  # CLI preview
target\release\zone.exe sort C:\Downloads            # CLI sort
```

## Features

- **7 smart categories** — Images, Videos, Audio, Documents, Archives, Programs,
  Code — matched by **103 extensions**, case-insensitively.
- **Preview mode** — prints the full plan first; nothing moves until you run Sort.
- **No collisions** — an existing name gets a number (`photo (1).jpg`); nothing is
  overwritten or deleted.
- **Safe by default** — only files directly inside the chosen folder move;
  subfolders are untouched and unknown file types are reported and left in place.
- **Private** — no accounts, no telemetry, no network calls. Works offline.
- **Fast and small** — pure Rust sort engine, no runtime, no dependencies.

## Categories

Images, Videos, Audio, Documents, Archives, Programs, Code — matched by
extension (case-insensitive, 103 extensions). Everything else stays put.

## License

MIT — see [LICENSE](LICENSE).
