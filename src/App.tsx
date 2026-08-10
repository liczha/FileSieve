import { useCallback, useEffect, useMemo, useState } from "react";
import { openPath } from "@tauri-apps/plugin-opener";

import * as api from "./api";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { ContextMenu, type MenuTarget } from "./components/ContextMenu";
import { DuplicatesView } from "./components/DuplicatesView";
import { ScanPanel } from "./components/ScanPanel";
import { SpaceView } from "./components/SpaceView";
import { formatBytes, formatCount } from "./format";
import { useI18n, type Locale } from "./i18n";
import type {
  Combine,
  DeleteMode,
  DeleteReport,
  Dimension,
  DuplicateReport,
  KeepRule,
  ScanProgress,
  ScanRequest,
  ScanSummary,
  SizeReport,
} from "./types";

type Tab = "duplicates" | "space";

const DEFAULT_SCAN: ScanRequest = {
  root: "",
  includeHidden: false,
  followSymlinks: false,
  minSize: 1024,
  maxSize: null,
  maxDepth: null,
  excludeGlobs: ["**/node_modules/**", "**/.git/**"],
  extensions: [],
};

const TOP_FILES = 100;
const MAX_FOLDER_DEPTH = 3;

export default function App() {
  const { t, locale, setLocale } = useI18n();

  const [scanRequest, setScanRequest] = useState<ScanRequest>(DEFAULT_SCAN);
  const [summary, setSummary] = useState<ScanSummary | null>(null);
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [tab, setTab] = useState<Tab>("duplicates");

  const [dimensions, setDimensions] = useState<Dimension[]>(["content"]);
  const [combine, setCombine] = useState<Combine>("any");
  const [imageThreshold, setImageThreshold] = useState(8);
  const [dupReport, setDupReport] = useState<DuplicateReport | null>(null);

  const [sizeReport, setSizeReport] = useState<SizeReport | null>(null);

  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [deleteMode, setDeleteMode] = useState<DeleteMode>("trash");
  const [dryRun, setDryRun] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [lastDelete, setLastDelete] = useState<DeleteReport | null>(null);
  const [menuTarget, setMenuTarget] = useState<MenuTarget | null>(null);

  useEffect(() => {
    const unlisten = api.onProgress(setProgress);
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  /** Byte size for every path the UI currently knows about. */
  const sizeByPath = useMemo(() => {
    const map = new Map<string, number>();
    dupReport?.groups.forEach((g) => g.files.forEach((f) => map.set(f.path, f.size)));
    sizeReport?.largestFiles.forEach((f) => map.set(f.path, f.size));
    return map;
  }, [dupReport, sizeReport]);

  const selectedBytes = useMemo(
    () => [...selected].reduce((sum, path) => sum + (sizeByPath.get(path) ?? 0), 0),
    [selected, sizeByPath],
  );

  const run = useCallback(async <T,>(work: () => Promise<T>): Promise<T | null> => {
    setBusy(true);
    setError(null);
    try {
      return await work();
    } catch (err) {
      setError(String(err));
      return null;
    } finally {
      setBusy(false);
      setProgress(null);
    }
  }, []);

  const doScan = useCallback(async () => {
    const result = await run(() => api.scanFolder(scanRequest));
    if (!result) return;
    // A new scan invalidates everything derived from the old one.
    setSummary(result);
    setDupReport(null);
    setSizeReport(null);
    setSelected(new Set());
    setLastDelete(null);
    // The space view is cheap; fill it eagerly so switching tabs is instant.
    const sizes = await api.analyzeSizes(TOP_FILES, MAX_FOLDER_DEPTH).catch(() => null);
    setSizeReport(sizes);
  }, [run, scanRequest]);

  const doFindDuplicates = useCallback(async () => {
    const report = await run(() =>
      api.findDuplicates({ dimensions, combine, imageThreshold }),
    );
    if (report) {
      setDupReport(report);
      setSelected(new Set());
    }
  }, [run, dimensions, combine, imageThreshold]);

  const toggle = useCallback((path: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  }, []);

  const autoSelect = useCallback(
    async (rule: KeepRule) => {
      const paths = await run(() => api.suggestDeletions(rule));
      if (paths) setSelected(new Set(paths));
    },
    [run],
  );

  const doDelete = useCallback(async () => {
    setConfirming(false);
    const report = await run(() =>
      api.deleteFiles({ paths: [...selected], mode: deleteMode, dryRun }),
    );
    if (!report) return;

    setLastDelete(report);
    setNotice(
      t(report.dryRun ? "deleteDoneDry" : "deleteDone", {
        ok: formatCount(report.succeeded, locale),
        failed: formatCount(report.failed, locale),
        size: formatBytes(report.freed),
      }),
    );

    if (!report.dryRun) {
      // Drop successfully deleted paths from the views rather than forcing a
      // rescan; anything that failed stays selected so the user can see it.
      const gone = new Set(report.outcomes.filter((o) => o.ok).map((o) => o.path));
      setSelected((prev) => new Set([...prev].filter((p) => !gone.has(p))));
      setDupReport((prev) =>
        prev
          ? {
              ...prev,
              groups: prev.groups
                .map((g) => ({ ...g, files: g.files.filter((f) => !gone.has(f.path)) }))
                .filter((g) => g.files.length > 1),
            }
          : prev,
      );
      setSizeReport((prev) =>
        prev
          ? { ...prev, largestFiles: prev.largestFiles.filter((f) => !gone.has(f.path)) }
          : prev,
      );
    }
  }, [run, selected, deleteMode, dryRun, t, locale]);

  const doRestore = useCallback(async () => {
    if (!lastDelete) return;
    const paths = lastDelete.outcomes.filter((o) => o.ok).map((o) => o.path);
    const count = await run(() => api.restoreFiles(paths));
    if (count !== null) setNotice(t("restored", { count: formatCount(count, locale) }));
  }, [run, lastDelete, t, locale]);

  const openContextMenu = useCallback(
    (e: React.MouseEvent, path: string, isFolder?: boolean) => {
      e.preventDefault();
      setMenuTarget({ x: e.clientX, y: e.clientY, path, isFolder });
    },
    [],
  );

  const revealPath = useCallback(async (path: string) => {
    try {
      await api.revealInFolder(path);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  const copyPath = useCallback(
    async (path: string) => {
      try {
        await navigator.clipboard.writeText(path);
      } catch {
        // Tauri's custom scheme is not always treated as a secure context, and
        // the async Clipboard API is unavailable when it is not. The old
        // selection-based route still works there.
        const scratch = document.createElement("textarea");
        scratch.value = path;
        scratch.style.position = "fixed";
        scratch.style.opacity = "0";
        document.body.appendChild(scratch);
        scratch.select();
        document.execCommand("copy");
        document.body.removeChild(scratch);
      }
      setNotice(t("pathCopied"));
    },
    [t],
  );

  const openLog = useCallback(async () => {
    const path = lastDelete?.logPath ?? (await api.logPath());
    if (path) await openPath(path).catch((e) => setError(String(e)));
  }, [lastDelete]);

  return (
    // Suppress the webview's own menu everywhere: rows that want one call
    // preventDefault and open ours, and the rest of the app should not offer
    // "Reload" and "Inspect" in a shipped desktop application.
    <div className="app" onContextMenu={(e) => e.preventDefault()}>
      <header className="topbar">
        <div className="brand">
          <Logo />
          <div>
            <div className="brand-name">{t("appName")}</div>
            <div className="brand-tagline">{t("tagline")}</div>
          </div>
        </div>
        <select
          className="locale"
          value={locale}
          onChange={(e) => setLocale(e.target.value as Locale)}
          aria-label={t("language")}
        >
          <option value="en">English</option>
          <option value="zh-CN">简体中文</option>
        </select>
      </header>

      <ScanPanel
        request={scanRequest}
        onChange={setScanRequest}
        onScan={doScan}
        busy={busy}
        summary={summary}
      />

      {progress && (
        <div className="progress">
          <div className="progress-label">
            {progress.phase === "scanning" ? t("scanning") : t("analyzing")}{" "}
            {formatCount(progress.scanned, locale)}
            {progress.total > 0 && ` / ${formatCount(progress.total, locale)}`}
          </div>
          <div className="progress-track">
            <div
              className={`progress-fill ${progress.total > 0 ? "" : "indeterminate"}`}
              style={
                progress.total > 0
                  ? { width: `${Math.min(100, (progress.scanned / progress.total) * 100)}%` }
                  : undefined
              }
            />
          </div>
          {progress.current && <div className="progress-path">{progress.current}</div>}
        </div>
      )}

      {error && (
        <div className="banner danger">
          <strong>{t("error")}:</strong> {error}
          <button className="link" onClick={() => setError(null)}>
            {t("dismiss")}
          </button>
        </div>
      )}

      {notice && (
        <div className="banner">
          {notice}
          <span className="banner-actions">
            <button className="link" onClick={openLog}>
              {t("viewLog")}
            </button>
            {lastDelete && !lastDelete.dryRun && lastDelete.mode === "trash" && (
              <button className="link" onClick={doRestore}>
                {t("restore")}
              </button>
            )}
            <button className="link" onClick={() => setNotice(null)}>
              {t("dismiss")}
            </button>
          </span>
        </div>
      )}

      <nav className="tabs">
        <button
          className={tab === "duplicates" ? "on" : ""}
          onClick={() => setTab("duplicates")}
        >
          {t("tabDuplicates")}
        </button>
        <button className={tab === "space" ? "on" : ""} onClick={() => setTab("space")}>
          {t("tabSpace")}
        </button>
      </nav>

      <main className="content">
        {tab === "duplicates" ? (
          <DuplicatesView
            dimensions={dimensions}
            combine={combine}
            imageThreshold={imageThreshold}
            onSettingsChange={(next) => {
              setDimensions(next.dimensions);
              setCombine(next.combine);
              setImageThreshold(next.imageThreshold);
            }}
            report={dupReport}
            busy={busy}
            hasScan={summary !== null}
            onRun={doFindDuplicates}
            selected={selected}
            onToggle={toggle}
            onAutoSelect={autoSelect}
            onClearSelection={() => setSelected(new Set())}
            onContextMenu={openContextMenu}
          />
        ) : (
          <SpaceView
            report={sizeReport}
            hasScan={summary !== null}
            selected={selected}
            onToggle={toggle}
            onContextMenu={openContextMenu}
          />
        )}
      </main>

      {selected.size > 0 && (
        <footer className="actionbar">
          <div className="stats">
            <strong>{formatCount(selected.size, locale)}</strong> {t("selected")}
            <span className="dot">·</span>
            <strong className="accent">{formatBytes(selectedBytes)}</strong>
          </div>

          <label className="field inline">
            <span>{t("deleteMode")}</span>
            <select
              value={deleteMode}
              onChange={(e) => setDeleteMode(e.target.value as DeleteMode)}
            >
              <option value="trash">{t("modeTrash")}</option>
              <option value="permanent">{t("modePermanent")}</option>
            </select>
          </label>

          <label className="check">
            <input
              type="checkbox"
              checked={dryRun}
              onChange={(e) => setDryRun(e.target.checked)}
            />
            <span>{t("dryRun")}</span>
          </label>

          <button
            className={`btn ${deleteMode === "permanent" && !dryRun ? "btn-danger" : "btn-primary"}`}
            disabled={busy}
            onClick={() => setConfirming(true)}
          >
            {busy ? t("deleting") : t("deleteSelected")}
          </button>
        </footer>
      )}

      <ContextMenu
        target={menuTarget}
        onClose={() => setMenuTarget(null)}
        onReveal={revealPath}
        onCopyPath={copyPath}
      />

      <ConfirmDialog
        open={confirming}
        count={selected.size}
        bytes={selectedBytes}
        mode={deleteMode}
        dryRun={dryRun}
        onCancel={() => setConfirming(false)}
        onConfirm={doDelete}
      />
    </div>
  );
}

function Logo() {
  return (
    <svg className="logo" viewBox="0 0 100 100" role="img" aria-hidden="true">
      <defs>
        <linearGradient id="fs-grad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="#6366f1" />
          <stop offset="100%" stopColor="#14b8a6" />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="96" height="96" rx="22" fill="url(#fs-grad)" />
      <path
        d="M23 24 H77 L55 55 V63 H45 V55 Z"
        fill="none"
        stroke="#fff"
        strokeWidth="5.5"
        strokeLinejoin="round"
        strokeLinecap="round"
      />
      <circle cx="50" cy="73" r="5" fill="#fff" />
      <circle cx="50" cy="85" r="3.6" fill="#fff" />
      <circle cx="50" cy="94" r="2.4" fill="#fff" />
    </svg>
  );
}
