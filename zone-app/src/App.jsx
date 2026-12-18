import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import "./styles.css";

/* --------------------------------------------------------------------------
   Category folders — colours are shared with the landing page demo.
   -------------------------------------------------------------------------- */
const CATEGORIES = [
  { name: "Images", color: "#2F6BFF" },
  { name: "Videos", color: "#E5484D" },
  { name: "Audio", color: "#E08A00" },
  { name: "Documents", color: "#1E9E6A" },
  { name: "Archives", color: "#7C4DDB" },
  { name: "Programs", color: "#0E9BB5" },
  { name: "Code", color: "#D6409F" },
];

const CAT_COLOR = Object.fromEntries(CATEGORIES.map((c) => [c.name, c.color]));

const DEFAULT_STATUS = "Pick a folder, or drop one anywhere in this window.";

/* --------------------------------------------------------------------------
   Browser demo — mirrors the Rust engine so `npm run dev` works without Tauri.
   -------------------------------------------------------------------------- */
const DEMO_PATH = "C:\\Users\\you\\Downloads";
const DEMO_FILES = [
  ["sunset.jpg", "Images"],
  ["IMG_2049.heic", "Images"],
  ["logo.svg", "Images"],
  ["hero@2x.png", "Images"],
  ["clip.mp4", "Videos"],
  ["reel.mov", "Videos"],
  ["demo.mp3", "Audio"],
  ["memo.m4a", "Audio"],
  ["report.pdf", "Documents"],
  ["budget.xlsx", "Documents"],
  ["notes.txt", "Documents"],
  ["backup.zip", "Archives"],
  ["setup.exe", "Programs"],
  ["main.rs", "Code"],
  ["app.tsx", "Code"],
  ["data.bak", null],
];

function demoLog(dryRun) {
  const lines = [];
  let moved = 0;
  let left = 0;
  for (const [name, cat] of DEMO_FILES) {
    if (!cat) {
      left += 1;
      lines.push({ ok: true, text: `left in place (unknown type): ${name}` });
      continue;
    }
    moved += 1;
    lines.push({
      ok: true,
      text: `${dryRun ? "[preview] " : ""}${name}  ->  ${cat}/${name}`,
    });
  }
  lines.push({
    ok: true,
    text: `Done. ${dryRun ? "would move" : "moved"} ${moved} file(s), left ${left} in place.`,
  });
  return lines;
}

/* --------------------------------------------------------------------------
   Log parsing — turns raw backend lines into structured rows + a summary.
   -------------------------------------------------------------------------- */
function parseLine(line) {
  const text = line.text;
  if (text.startsWith("Done.")) return { kind: "summary", text };

  const left = /^left in place \(unknown type\):\s*(.+)$/.exec(text);
  if (left) return { kind: "left", file: left[1], text };

  const move = /^(?:\[preview\]\s*)?(.+?)\s+->\s+([A-Za-z]+)\/(.+)$/.exec(text);
  if (move && CAT_COLOR[move[2]]) {
    return {
      kind: "move",
      preview: text.startsWith("[preview]"),
      file: move[1],
      cat: move[2],
      dest: move[3],
      text,
    };
  }

  if (
    !line.ok ||
    text.includes("FAILED") ||
    text.includes("Cannot") ||
    text.includes("Skipping")
  ) {
    return { kind: "error", text };
  }
  return { kind: "info", text };
}

function summarize(parsed) {
  const done = parsed.find((p) => p.kind === "summary");
  if (!done) return null;
  const m = /Done\.\s+(moved|would move)\s+(\d+)\s+file\(s\),\s+left\s+(\d+)\s+in place\./.exec(
    done.text,
  );
  if (!m) return null;
  return {
    preview: m[1] === "would move",
    moved: Number(m[2]),
    left: Number(m[3]),
    errors: parsed.filter((p) => p.kind === "error").length,
    text: done.text,
  };
}

function leafName(p) {
  const parts = String(p).trim().split(/[\\/]+/).filter(Boolean);
  return parts[parts.length - 1] || p;
}

function statusAfter(path, dryRun, log) {
  const has = Boolean(path.trim());
  const parsed = log.map(parseLine);
  const sum = summarize(parsed);
  if (sum) {
    if (sum.preview) {
      return `Preview finished: ${sum.moved} would move, ${sum.left} left in place. Nothing was touched.`;
    }
    if (sum.errors > 0) {
      return `Finished: ${sum.moved} moved, ${sum.errors} problem${sum.errors === 1 ? "" : "s"} to check.`;
    }
    return `Finished: moved ${sum.moved}, left ${sum.left} in place.`;
  }
  const first = parsed[0];
  if (first && first.kind === "error") return first.text;
  if (dryRun) return "Preview mode: nothing will be moved.";
  return has ? "Ready. Press Sort Files." : DEFAULT_STATUS;
}

/* --------------------------------------------------------------------------
   Small inline icons
   -------------------------------------------------------------------------- */
function ZoneMark({ size = 34 }) {
  return (
    <svg
      className="zone-mark"
      width={size}
      height={size}
      viewBox="0 0 36 36"
      aria-hidden="true"
    >
      <path
        d="M2.5 9.2A3.7 3.7 0 0 1 6.2 5.5h7.3c1 0 1.9.4 2.6 1.1l2.1 2.2h11.6a3.7 3.7 0 0 1 3.7 3.7v14.3a3.7 3.7 0 0 1-3.7 3.7H6.2a3.7 3.7 0 0 1-3.7-3.7z"
        fill="#FFC63D"
        stroke="#101A33"
        strokeWidth="2.2"
        strokeLinejoin="round"
      />
      <path
        d="M12.2 13.4h11.6L12.6 23.2h11.4"
        fill="none"
        stroke="#101A33"
        strokeWidth="2.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function FolderGlyph({ color }) {
  return (
    <svg className="folder-glyph" width="19" height="16" viewBox="0 0 20 17" aria-hidden="true">
      <path
        d="M0.8 3.2A2.2 2.2 0 0 1 3 1h4.1c.6 0 1.2.3 1.6.8l1.2 1.4H17a2.2 2.2 0 0 1 2.2 2.2v8.4A2.2 2.2 0 0 1 17 16H3a2.2 2.2 0 0 1-2.2-2.2z"
        fill={color}
      />
      <path d="M0.8 5.6h18.4" stroke="rgba(16,26,51,.28)" strokeWidth="1" />
    </svg>
  );
}

function FolderOutline({ size = 22 }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M3 7.5A2.5 2.5 0 0 1 5.5 5h3.6l2.2 2.4h7.2A2.5 2.5 0 0 1 21 9.9v7.6a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z" />
    </svg>
  );
}

function ShieldCheck() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.9"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 3 5 6v5.4c0 4.2 2.9 7.9 7 9.6 4.1-1.7 7-5.4 7-9.6V6z" />
      <path d="m9 12 2.2 2.2L15.2 10" />
    </svg>
  );
}

function SortIcon() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.4"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 4v11m0 0-4.4-4.4M12 15l4.4-4.4M5 20h14" />
    </svg>
  );
}

/* --------------------------------------------------------------------------
   App
   -------------------------------------------------------------------------- */
export default function App() {
  const inTauri = useMemo(() => {
    try {
      return isTauri();
    } catch {
      return false;
    }
  }, []);

  const [path, setPath] = useState("");
  const [dryRun, setDryRun] = useState(false);
  const [log, setLog] = useState([]);
  const [status, setStatus] = useState(DEFAULT_STATUS);
  const [busy, setBusy] = useState(false);
  const [dropActive, setDropActive] = useState(false);
  const logRef = useRef(null);

  const parsed = useMemo(() => log.map(parseLine), [log]);
  const summary = useMemo(() => summarize(parsed), [parsed]);
  const hasPath = Boolean(path.trim());

  // Per-category counts derived from the activity log.
  const counts = useMemo(() => {
    const c = Object.fromEntries(CATEGORIES.map((x) => [x.name, 0]));
    for (const line of parsed) {
      if (line.kind === "move" && c[line.cat] !== undefined) c[line.cat] += 1;
    }
    return c;
  }, [parsed]);

  // Native drag & drop: accept a dropped folder anywhere in the window.
  useEffect(() => {
    let unlistenFn;
    try {
      getCurrentWebviewWindow()
        .onDragDropEvent((event) => {
          const { payload } = event;
          if (payload.type === "enter" || payload.type === "over") {
            setDropActive(true);
          } else if (payload.type === "leave") {
            setDropActive(false);
          } else if (payload.type === "drop") {
            setDropActive(false);
            const dropped = payload.paths && payload.paths[0];
            if (dropped) {
              setPath(dropped);
              setStatus(
                dryRun
                  ? `Preview mode: nothing will be moved. "${leafName(dropped)}" is selected.`
                  : `Selected "${leafName(dropped)}". Press Sort Files when ready.`,
              );
            }
          }
        })
        .then((fn) => {
          unlistenFn = fn;
        })
        .catch(() => {});
    } catch {
      // not running inside Tauri (browser dev mode)
    }
    return () => {
      if (unlistenFn) unlistenFn();
    };
  }, [dryRun]);

  // Keep the log scrolled to the bottom.
  useEffect(() => {
    if (logRef.current) logRef.current.scrollTop = logRef.current.scrollHeight;
  }, [log]);

  const pickFolder = useCallback(async () => {
    if (!inTauri) {
      setPath(DEMO_PATH);
      setStatus(
        dryRun
          ? "Preview mode: nothing will be moved."
          : 'Selected "Downloads". Press Sort Files.',
      );
      return;
    }
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: path.trim() || undefined,
      });
      if (selected) {
        setPath(selected);
        setStatus(`Selected "${leafName(selected)}". Press Sort Files when ready.`);
      }
    } catch (err) {
      setStatus(String(err));
    }
  }, [dryRun, inTauri, path]);

  const runSort = useCallback(async () => {
    const trimmed = path.trim();
    if (!trimmed || busy) return;
    setBusy(true);
    setStatus(dryRun ? "Building the preview…" : "Sorting…");
    try {
      let result;
      if (inTauri) {
        result = await invoke("sort_folder_cmd", { path: trimmed, dryRun });
      } else {
        await new Promise((r) => setTimeout(r, 700));
        result = demoLog(dryRun);
      }
      const lines = result || [];
      setLog(lines);
      setStatus(statusAfter(trimmed, dryRun, lines));
    } catch (err) {
      const message = String(err);
      setLog([{ ok: false, text: message }]);
      setStatus(message);
    } finally {
      setBusy(false);
    }
  }, [busy, dryRun, inTauri, path]);

  const togglePreview = () => {
    const next = !dryRun;
    setDryRun(next);
    if (!summary) {
      setStatus(
        next
          ? "Preview mode: nothing will be moved."
          : hasPath
            ? "Ready. Press Sort Files."
            : DEFAULT_STATUS,
      );
    }
  };

  const clearLog = () => {
    setLog([]);
    setStatus(
      dryRun
        ? "Preview mode: nothing will be moved."
        : hasPath
          ? "Ready. Press Sort Files."
          : DEFAULT_STATUS,
    );
  };

  const sortLabel = busy
    ? dryRun
      ? "Previewing…"
      : "Sorting…"
    : dryRun
      ? "Run preview"
      : "Sort Files";

  return (
    <div className={`app${dropActive ? " is-dropping" : ""}`}>
      {/* ---------- left rail: category folders ---------- */}
      <aside className="rail">
        <div className="rail-brand">
          <ZoneMark size={38} />
          <div className="rail-brand-text">
            <span className="rail-name">ZONE</span>
            <span className="rail-sub">file organizer</span>
          </div>
        </div>

        <div className="rail-section">
          <p className="rail-label">Category folders</p>
          <ul className="folders">
            {CATEGORIES.map((cat) => {
              const n = counts[cat.name];
              return (
                <li
                  className={`folder-row${n ? " has-files" : ""}`}
                  style={{ "--c": cat.color }}
                  key={cat.name}
                >
                  <FolderGlyph color={cat.color} />
                  <span className="folder-name">{cat.name}</span>
                  {n > 0 ? (
                    <span className="folder-count" key={n}>
                      {n}
                    </span>
                  ) : (
                    <span className="folder-count zero">0</span>
                  )}
                </li>
              );
            })}
          </ul>
        </div>

        <div className="rail-foot">
          <ShieldCheck />
          <p>
            <b>Safe by default.</b> ZONE never deletes or overwrites files. Name
            clashes get a number instead.
          </p>
        </div>
      </aside>

      {/* ---------- centre: pick a folder + sort ---------- */}
      <main className="stage">
        <header className="stage-head">
          <h1>Organize a folder</h1>
          <p>
            Drop a folder anywhere in this window, paste a path, or browse for
            one.
          </p>
        </header>

        <section className={`tray${dropActive ? " active" : ""}`}>
          <div className="tray-tab">
            <FolderOutline size={15} />
            <span>{hasPath ? leafName(path) : "Folder to sort"}</span>
          </div>
          <div className="tray-body">
            <div className="tray-intro">
              <span className="tray-icon">
                <FolderOutline size={24} />
              </span>
              <div>
                <h2>
                  {hasPath ? "Ready to sort this folder" : "Which folder needs tidying?"}
                </h2>
                <p>
                  Files directly inside move into seven folders. Subfolders are
                  left exactly as they are.
                </p>
              </div>
            </div>
            <div className="path-row">
              <FolderOutline size={18} />
              <input
                aria-label="Folder path"
                value={path}
                onChange={(e) => {
                  const v = e.target.value;
                  setPath(v);
                  if (!v.trim()) setStatus(DEFAULT_STATUS);
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") runSort();
                }}
                placeholder="C:\Users\you\Downloads"
                spellCheck={false}
                autoComplete="off"
              />
              <button type="button" className="btn outline" onClick={pickFolder}>
                Browse…
              </button>
            </div>
          </div>
        </section>

        <div className="controls">
          <button
            type="button"
            className={`preview-toggle${dryRun ? " on" : ""}`}
            onClick={togglePreview}
            role="switch"
            aria-checked={dryRun}
            disabled={busy}
          >
            <span className="toggle-track">
              <span className="toggle-thumb" />
            </span>
            <span className="toggle-text">
              <b>Preview mode</b>
              <small>Plan only, move nothing</small>
            </span>
          </button>

          <button
            type="button"
            className="btn-sort"
            disabled={busy || !hasPath}
            onClick={runSort}
          >
            {busy ? <span className="spinner" aria-hidden="true" /> : <SortIcon />}
            <span>{sortLabel}</span>
          </button>
        </div>

        {summary && (
          <section
            className={`outcome${summary.preview ? " plan" : ""}${
              summary.errors ? " warn" : ""
            }`}
            aria-live="polite"
          >
            <span className="outcome-stamp">
              {summary.preview ? "Plan" : summary.errors ? "Check" : "Done"}
            </span>
            <dl className="outcome-nums">
              <div>
                <dt>{summary.preview ? "would move" : "moved"}</dt>
                <dd>{summary.moved}</dd>
              </div>
              <div>
                <dt>left in place</dt>
                <dd>{summary.left}</dd>
              </div>
              {summary.errors > 0 && (
                <div className="bad">
                  <dt>failed</dt>
                  <dd>{summary.errors}</dd>
                </div>
              )}
            </dl>
            <p className="outcome-note">
              {summary.preview
                ? "Nothing was touched. Turn Preview off to apply the plan."
                : summary.errors
                  ? "Some files could not be moved. Check the activity log."
                  : "That’s it. Every file is in its folder."}
            </p>
          </section>
        )}

        <ul className="stage-notes" aria-label="How ZONE keeps your files safe">
          <li>Nothing is deleted</li>
          <li>
            Name clashes become <code>photo (1).jpg</code>
          </li>
          <li>Unknown types stay put</li>
        </ul>
      </main>

      {/* ---------- right: activity receipt ---------- */}
      <aside className="activity">
        <div className="activity-head">
          <h2>Activity</h2>
          {log.length > 0 && <span className="count-badge">{log.length}</span>}
          <button
            type="button"
            className="btn-clear"
            onClick={clearLog}
            disabled={log.length === 0}
          >
            Clear
          </button>
        </div>

        <div className="log" ref={logRef} aria-live="polite">
          {log.length === 0 ? (
            <div className="empty">
              <span className="empty-ico">
                <FolderOutline size={30} />
              </span>
              <p className="empty-title">No activity yet</p>
              <p className="empty-sub">
                Pick a folder and press Sort Files. Every move shows up here, on
                the record.
              </p>
            </div>
          ) : (
            <div className="log-card">
              {parsed.map((line, i) => {
                const style = {
                  "--i": Math.min(i, 14),
                  ...(line.cat ? { "--c": CAT_COLOR[line.cat] } : null),
                };
                if (line.kind === "move") {
                  return (
                    <div
                      className={`log-row move${line.preview ? " preview" : ""}`}
                      style={style}
                      key={i}
                    >
                      <span className="log-mark" aria-hidden="true">
                        {line.preview ? "⇢" : "→"}
                      </span>
                      <span className="log-text">
                        <span className="log-src">{line.file}</span>
                        <span className="log-arrow" aria-hidden="true">
                          →
                        </span>
                        <span className="log-dst">
                          <i className="log-dot" />
                          {line.cat}/{line.dest}
                        </span>
                      </span>
                    </div>
                  );
                }
                if (line.kind === "left") {
                  return (
                    <div className="log-row left" style={style} key={i}>
                      <span className="log-mark" aria-hidden="true">
                        ·
                      </span>
                      <span className="log-text">
                        left in place: <span className="log-src">{line.file}</span>
                      </span>
                    </div>
                  );
                }
                if (line.kind === "summary") {
                  return (
                    <div className="log-row summary" style={style} key={i}>
                      <span className="log-mark" aria-hidden="true">
                        ✓
                      </span>
                      <span className="log-text">{line.text}</span>
                    </div>
                  );
                }
                if (line.kind === "error") {
                  return (
                    <div className="log-row error" style={style} key={i}>
                      <span className="log-mark" aria-hidden="true">
                        !
                      </span>
                      <span className="log-text">{line.text}</span>
                    </div>
                  );
                }
                return (
                  <div className="log-row info" style={style} key={i}>
                    <span className="log-mark" aria-hidden="true">
                      •
                    </span>
                    <span className="log-text">{line.text}</span>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </aside>

      {/* ---------- bottom status bar ---------- */}
      <footer className="statusbar">
        <span
          className={`status-dot${busy ? " busy" : ""}${
            parsed[0] && parsed[0].kind === "error" ? " err" : ""
          }`}
        />
        <span className="status-text" role="status">
          {status}
        </span>
        <span className="status-right">
          ZONE v1.0 · {inTauri ? "Rust + React" : "browser demo"}
        </span>
      </footer>

      {dropActive && (
        <div className="drop-veil" aria-hidden="true">
          <div className="drop-veil-card">
            <FolderOutline size={30} />
            <span>Drop the folder to select it</span>
          </div>
        </div>
      )}
    </div>
  );
}
