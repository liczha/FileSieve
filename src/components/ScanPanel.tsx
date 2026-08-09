import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { useI18n } from "../i18n";
import { formatBytes, formatCount, formatDuration } from "../format";
import type { ScanRequest, ScanSummary } from "../types";

interface Props {
  request: ScanRequest;
  onChange: (next: ScanRequest) => void;
  onScan: () => void;
  busy: boolean;
  summary: ScanSummary | null;
}

const MIN_SIZE_CHOICES = [0, 1024, 100 * 1024, 1024 * 1024, 10 * 1024 * 1024];

export function ScanPanel({ request, onChange, onScan, busy, summary }: Props) {
  const { t, locale } = useI18n();
  const [showOptions, setShowOptions] = useState(false);
  const [showErrors, setShowErrors] = useState(false);

  async function pickFolder() {
    const picked = await open({ directory: true, multiple: false });
    if (typeof picked === "string") {
      onChange({ ...request, root: picked });
    }
  }

  return (
    <section className="panel scan-panel">
      <div className="scan-row">
        <button className="btn" onClick={pickFolder} disabled={busy}>
          {t("chooseFolder")}
        </button>
        <div className="scan-path" title={request.root || undefined}>
          {request.root || <span className="muted">{t("noFolderChosen")}</span>}
        </div>
        <button
          className="btn btn-ghost"
          onClick={() => setShowOptions((v) => !v)}
          aria-expanded={showOptions}
        >
          {t("settings")} {showOptions ? "▴" : "▾"}
        </button>
        <button className="btn btn-primary" onClick={onScan} disabled={busy || !request.root}>
          {busy ? t("scanning") : summary ? t("rescan") : t("scan")}
        </button>
      </div>

      {showOptions && (
        <div className="options-grid">
          <label className="check">
            <input
              type="checkbox"
              checked={request.includeHidden}
              onChange={(e) => onChange({ ...request, includeHidden: e.target.checked })}
            />
            <span>{t("includeHidden")}</span>
          </label>

          <label className="check">
            <input
              type="checkbox"
              checked={request.followSymlinks}
              onChange={(e) => onChange({ ...request, followSymlinks: e.target.checked })}
            />
            <span>{t("followSymlinks")}</span>
          </label>

          <label className="field">
            <span>{t("minSize")}</span>
            <select
              value={request.minSize}
              onChange={(e) => onChange({ ...request, minSize: Number(e.target.value) })}
            >
              {MIN_SIZE_CHOICES.map((size) => (
                <option key={size} value={size}>
                  {size === 0 ? "—" : formatBytes(size)}
                </option>
              ))}
            </select>
          </label>

          <label className="field">
            <span>{t("maxDepth")}</span>
            <input
              type="number"
              min={1}
              placeholder={t("unlimited")}
              value={request.maxDepth ?? ""}
              onChange={(e) =>
                onChange({
                  ...request,
                  maxDepth: e.target.value ? Number(e.target.value) : null,
                })
              }
            />
          </label>

          <label className="field field-wide">
            <span>{t("extensions")}</span>
            <input
              type="text"
              placeholder={t("extensionsHint")}
              value={request.extensions.join(", ")}
              onChange={(e) =>
                onChange({
                  ...request,
                  extensions: e.target.value
                    .split(",")
                    .map((s) => s.trim().replace(/^\./, "").toLowerCase())
                    .filter(Boolean),
                })
              }
            />
          </label>

          <label className="field field-wide">
            <span>{t("excludeGlobs")}</span>
            <textarea
              rows={3}
              placeholder={t("excludeGlobsHint")}
              value={request.excludeGlobs.join("\n")}
              onChange={(e) =>
                onChange({
                  ...request,
                  excludeGlobs: e.target.value
                    .split("\n")
                    .map((s) => s.trim())
                    .filter(Boolean),
                })
              }
            />
          </label>
        </div>
      )}

      {summary && (
        <div className="summary">
          <strong>{formatCount(summary.fileCount, locale)}</strong> {t("filesFound")}
          <span className="dot">·</span>
          <strong>{formatBytes(summary.totalSize)}</strong> {t("totalSize")}
          <span className="dot">·</span>
          {formatCount(summary.skippedCount, locale)} {t("skipped")}
          <span className="dot">·</span>
          {t("elapsed")} {formatDuration(summary.elapsedMs)}
          {summary.errors.length > 0 && (
            <>
              <span className="dot">·</span>
              <button className="link warn" onClick={() => setShowErrors((v) => !v)}>
                {formatCount(summary.errors.length, locale)} {t("scanErrors")}
              </button>
            </>
          )}
        </div>
      )}

      {showErrors && summary && summary.errors.length > 0 && (
        <div className="error-list">
          <div className="error-list-title">{t("scanErrorsTitle")}</div>
          <ul>
            {summary.errors.slice(0, 50).map((err, i) => (
              <li key={i}>
                <code>{err.path}</code> — {err.message}
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}
