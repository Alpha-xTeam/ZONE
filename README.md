<div align="center">
  <img src="assets/banner.png" alt="ZONE — one click. Everything in its place." width="100%">
</div>

<div align="center">

<a href="https://github.com/Alpha-xTeam/ZONE/releases/latest"><img src="https://img.shields.io/badge/release-v1.0.0-FFC63D?style=for-the-badge&amp;labelColor=101A33&amp;logo=github&amp;logoColor=F4F1E8" alt="Latest release: v1.0.0" height="28"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-FFC63D?style=for-the-badge&amp;labelColor=101A33&amp;logo=opensourceinitiative&amp;logoColor=FFC63D" alt="License: MIT" height="28"></a>
<a href="#download"><img src="https://img.shields.io/badge/platform-Windows%20x64-1E36D2?style=for-the-badge&amp;labelColor=101A33&amp;logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyMCAyMCI%2BPHBhdGggZmlsbD0iI0Y0RjFFOCIgZD0iTTAgMi44NSA4LjEgMS43M3Y3LjcxSDB6TTkuMDUuNDYgMjAgMHY4LjMySDkuMDV6TTAgMTAuNTZoOC4xdjcuNzFMMCAxNy4xNXpNOS4wNSAxMC41NkgyMFYyMGwtMTAuOTUtMS41eiIvPjwvc3ZnPg%3D%3D&amp;logoColor=F4F1E8" alt="Platform: Windows x64" height="28"></a>

<a href="https://tauri.app"><img src="https://img.shields.io/badge/stack-Tauri%202-1E36D2?style=for-the-badge&amp;labelColor=101A33&amp;logo=tauri&amp;logoColor=F4F1E8" alt="Tauri 2" height="28"></a>
<a href="https://react.dev"><img src="https://img.shields.io/badge/stack-React%2019-1E36D2?style=for-the-badge&amp;labelColor=101A33&amp;logo=react&amp;logoColor=F4F1E8" alt="React 19" height="28"></a>
<a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/engine-Rust-1E36D2?style=for-the-badge&amp;labelColor=101A33&amp;logo=rust&amp;logoColor=F4F1E8" alt="Rust engine" height="28"></a>
<a href="https://vite.dev"><img src="https://img.shields.io/badge/build-Vite%208-1E36D2?style=for-the-badge&amp;labelColor=101A33&amp;logo=vite&amp;logoColor=F4F1E8" alt="Vite 8" height="28"></a>

</div>

<div align="center">
  <a href="https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64-setup.exe"><img src="assets/btn-installer.png" width="400" alt="Download for Windows — installer, 1.6 MB"></a>
  <br>
  <a href="https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE.exe"><img src="assets/btn-portable.png" width="247" alt="Portable ZONE.exe — 4.5 MB"></a>
  &nbsp;
  <a href="https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64_en-US.msi"><img src="assets/btn-msi.png" width="208" alt="MSI installer — 2.4 MB"></a>
  <br>
  <sub>Windows 10/11 x64 &nbsp;·&nbsp; unsigned builds, SmartScreen may ask once &nbsp;·&nbsp; <a href="https://github.com/Alpha-xTeam/ZONE/releases">all releases</a></sub>
</div>

---

**ZONE** is a one-click file organizer for Windows. Pick a folder, press **Sort Files**, and every file lands in one of seven tidy folders — Images, Videos, Audio, Documents, Archives, Programs and Code. Unknown files stay exactly where they are. Nothing is ever deleted or overwritten, and nothing leaves your computer.

Built in Rust with a small Tauri + React desktop window. Free and open source under the MIT license.

## See it sort

<p align="center">
  <img src="assets/demo.gif" alt="ZONE in action: Preview mode plans 15 moves, then Sort Files moves the files into seven folders" width="880">
</p>

<table>
  <tr>
    <td width="50%" align="center" valign="top">
      <img src="assets/screenshot-preview.png" width="100%" alt="Preview mode with a PLAN stamp: 15 would move, 1 left in place"><br>
      <sub><b>Preview</b> — the whole plan, before anything moves</sub>
    </td>
    <td width="50%" align="center" valign="top">
      <img src="assets/screenshot-done.png" width="100%" alt="After sorting: DONE stamp, 15 moved, 1 left in place, receipt on the right"><br>
      <sub><b>Done</b> — each move written to the activity receipt</sub>
    </td>
  </tr>
</table>

## Everything a messy folder needs

<table>
  <tr>
    <td width="56" align="center" valign="top"><img src="assets/icons/folders.svg" width="38" alt=""></td>
    <td valign="top"><b>Seven smart folders, 103 extensions</b><br>Images, Videos, Audio, Documents, Archives, Programs and Code, matched case-insensitively. Unknown file types are reported and left alone.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/preview.svg" width="38" alt=""></td>
    <td valign="top"><b>Preview first</b><br>Flip Preview mode and ZONE prints the whole plan — every file and its destination — before a single byte moves.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/receipt.svg" width="38" alt=""></td>
    <td valign="top"><b>A receipt for every run</b><br>The activity panel logs every move and skip, then closes with the tally: <code>Done. moved 15 file(s), left 1 in place.</code></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/shield.svg" width="38" alt=""></td>
    <td valign="top"><b>Careful by default</b><br>Name collisions become <code>photo (1).jpg</code>; nothing is deleted or overwritten. Only files directly inside the chosen folder move — subfolders are untouched.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/lock.svg" width="38" alt=""></td>
    <td valign="top"><b>Private and offline</b><br>No accounts, no telemetry, no network calls. The sort engine is local Rust from start to finish.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/bolt.svg" width="38" alt=""></td>
    <td valign="top"><b>Fast and small</b><br>A 4.5 MB portable exe, no runtime bundle and no dependencies. Sorting thousands of files takes a fraction of a second.</td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="assets/icons/terminal.svg" width="38" alt=""></td>
    <td valign="top"><b>Desktop app and CLI</b><br>The Tauri + React window in the demo, plus a standalone Rust build with an egui window and <code>zone.exe sort &lt;dir&gt; [--dry-run]</code>.</td>
  </tr>
</table>

## Seven folders, 103 extensions

<table>
  <tr>
    <th></th>
    <th align="left">Folder</th>
    <th align="right">Count</th>
    <th align="left">Matched extensions</th>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-images.svg" width="28" alt=""></td>
    <td><b>Images</b></td>
    <td align="right">18</td>
    <td><code>.jpg</code> <code>.jpeg</code> <code>.png</code> <code>.gif</code> <code>.webp</code> <code>.bmp</code> <code>.svg</code> <code>.ico</code> <code>.tif</code> <code>.tiff</code> <code>.heic</code> <code>.heif</code> <code>.avif</code> <code>.raw</code> <code>.cr2</code> <code>.nef</code> <code>.dng</code> <code>.psd</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-videos.svg" width="28" alt=""></td>
    <td><b>Videos</b></td>
    <td align="right">11</td>
    <td><code>.mp4</code> <code>.mkv</code> <code>.avi</code> <code>.mov</code> <code>.wmv</code> <code>.flv</code> <code>.webm</code> <code>.m4v</code> <code>.mpg</code> <code>.mpeg</code> <code>.3gp</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-audio.svg" width="28" alt=""></td>
    <td><b>Audio</b></td>
    <td align="right">11</td>
    <td><code>.mp3</code> <code>.wav</code> <code>.flac</code> <code>.aac</code> <code>.ogg</code> <code>.oga</code> <code>.m4a</code> <code>.wma</code> <code>.opus</code> <code>.aiff</code> <code>.mid</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-documents.svg" width="28" alt=""></td>
    <td><b>Documents</b></td>
    <td align="right">16</td>
    <td><code>.pdf</code> <code>.doc</code> <code>.docx</code> <code>.xls</code> <code>.xlsx</code> <code>.ppt</code> <code>.pptx</code> <code>.txt</code> <code>.md</code> <code>.rtf</code> <code>.odt</code> <code>.ods</code> <code>.odp</code> <code>.csv</code> <code>.epub</code> <code>.mobi</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-archives.svg" width="28" alt=""></td>
    <td><b>Archives</b></td>
    <td align="right">10</td>
    <td><code>.zip</code> <code>.rar</code> <code>.7z</code> <code>.tar</code> <code>.gz</code> <code>.bz2</code> <code>.xz</code> <code>.zst</code> <code>.iso</code> <code>.cab</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-programs.svg" width="28" alt=""></td>
    <td><b>Programs</b></td>
    <td align="right">12</td>
    <td><code>.exe</code> <code>.msi</code> <code>.appx</code> <code>.msix</code> <code>.apk</code> <code>.deb</code> <code>.rpm</code> <code>.appimage</code> <code>.bat</code> <code>.cmd</code> <code>.ps1</code> <code>.lnk</code></td>
  </tr>
  <tr>
    <td align="center"><img src="assets/icons/cat-code.svg" width="28" alt=""></td>
    <td><b>Code</b></td>
    <td align="right">25</td>
    <td><code>.rs</code> <code>.py</code> <code>.js</code> <code>.ts</code> <code>.jsx</code> <code>.tsx</code> <code>.html</code> <code>.css</code> <code>.scss</code> <code>.json</code> <code>.toml</code> <code>.yaml</code> <code>.yml</code> <code>.xml</code> <code>.c</code> <code>.cpp</code> <code>.h</code> <code>.hpp</code> <code>.cs</code> <code>.java</code> <code>.go</code> <code>.php</code> <code>.sh</code> <code>.sql</code> <code>.ipynb</code></td>
  </tr>
</table>

Everything else is reported in the activity log and left in place.

## How it treats your files

```text
photo.jpg   →  Images/photo.jpg        first copy moves as-is
photo.jpg   →  Images/photo (1).jpg    collision renamed — both files survive
notes.bak   →  left in place (unknown type)
```

- Only files **directly inside** the chosen folder are considered; subfolders are never touched.
- Every move is verified and written to the log; failures are reported, never hidden.
- Preview mode uses the same engine with `dry_run: true`, so the plan matches the real run.

## Download

| Build | File | Size |
|:---|:---|---:|
| **Installer** · recommended | [`ZONE_1.0.0_x64-setup.exe`](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64-setup.exe) | 1.57 MB |
| **MSI installer** | [`ZONE_1.0.0_x64_en-US.msi`](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE_1.0.0_x64_en-US.msi) | 2.35 MB |
| **Portable** · no install | [`ZONE.exe`](https://github.com/Alpha-xTeam/ZONE/releases/download/v1.0.0/ZONE.exe) | 4.53 MB |

Every build is attached to [Releases](https://github.com/Alpha-xTeam/ZONE/releases/latest). They are unsigned, so Windows SmartScreen may show a warning on first launch.

## Run and build

### Desktop app — Tauri 2 + React

```powershell
cd zone-app
npm install
npm run tauri dev      # develop with hot reload
npm run tauri build    # ZONE.exe + MSI and NSIS installers
```

Builds land in `zone-app/src-tauri/target/release/` (`ZONE.exe`, with installers under `bundle/`).
Use the MSVC toolchain on Windows (`rustup default stable-x86_64-pc-windows-msvc`); the GNU toolchain needs `dlltool.exe` from MinGW for some crates.

### Standalone Rust build — no Node.js

```powershell
cd app
cargo build --release
target\release\zone.exe                              # egui window
target\release\zone.exe sort C:\Downloads --dry-run  # CLI preview
target\release\zone.exe sort C:\Downloads            # CLI sort
```

### Frontend-only preview

```powershell
cd zone-app
npm run dev    # http://localhost:1420 — backend simulated in the browser
```

## Project layout

```text
ZONE/
├── zone-app/              desktop app: Tauri 2 (Rust backend) + React 19 (Vite 8)
│   ├── src/               React UI — App.jsx, styles.css, bundled fonts
│   ├── src-tauri/         sort engine + Tauri commands (src/lib.rs)
│   └── public/            favicon
├── app/                   standalone Rust build — egui window + CLI
├── assets/                README media — banner, demo, screenshots, icons
├── LICENSE                MIT
└── README.md
```

## License

MIT © ZONE contributors. See [LICENSE](LICENSE).
