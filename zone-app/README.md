# ZONE — desktop app (Tauri 2 + React)

The native ZONE window: an ink category rail, a folder-tab tray for the path,
a Preview switch, a yellow **Sort Files** button, an outcome stamp strip and
an activity "receipt". The sort engine lives in `src-tauri/src/lib.rs`; the
UI in `src/App.jsx` and `src/styles.css` follows the shared **Sorting Desk**
system documented in [`../DESIGN.md`](../DESIGN.md).

## Run and build

```powershell
npm install
npm run tauri dev     # develop with hot reload
npm run tauri build   # builds ZONE.exe + MSI and NSIS installers
```

Outputs land in `src-tauri/target/release/`:

- `ZONE.exe` — portable executable
- `bundle/msi/ZONE_1.0.0_x64_en-US.msi`
- `bundle/nsis/ZONE_1.0.0_x64-setup.exe`

Build with the MSVC toolchain on Windows
(`rustup default stable-x86_64-pc-windows-msvc`).

## Frontend only

```powershell
npm run dev    # UI at http://localhost:1420, backend simulated in the browser
```

When Tauri APIs are not available the UI runs a small in-browser demo that
mirrors the Rust engine, so the interface can be previewed without compiling
Rust.
