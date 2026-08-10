import { useI18n } from "../i18n";
import { formatBytes, formatCount, parentDir } from "../format";
import type { SizeReport } from "../types";

interface Props {
  report: SizeReport | null;
  hasScan: boolean;
  selected: Set<string>;
  onToggle: (path: string) => void;
  onContextMenu: (e: React.MouseEvent, path: string, isFolder?: boolean) => void;
}

/** Proportional bar behind each row, so relative weight reads at a glance. */
function Bar({ value, max }: { value: number; max: number }) {
  const pct = max > 0 ? Math.max(1, (value / max) * 100) : 0;
  return <span className="bar" style={{ width: `${pct}%` }} aria-hidden="true" />;
}

export function SpaceView({ report, hasScan, selected, onToggle, onContextMenu }: Props) {
  const { t, locale } = useI18n();

  if (!hasScan || !report) {
    return <p className="empty">{t("spaceEmpty")}</p>;
  }

  const maxFile = report.largestFiles[0]?.size ?? 0;
  const maxFolder = report.folders[0]?.size ?? 0;
  const maxExt = report.byExtension[0]?.size ?? 0;
  const share = (size: number) =>
    report.totalSize > 0 ? ((size / report.totalSize) * 100).toFixed(1) : "0.0";

  return (
    <div className="view space-view">
      <section className="panel">
        <div className="panel-title">{t("topFiles")}</div>
        <ul className="rank-list">
          {report.largestFiles.map((file) => (
            <li
              key={file.path}
              className={selected.has(file.path) ? "picked" : ""}
              onContextMenu={(e) => onContextMenu(e, file.path)}
            >
              <label>
                <input
                  type="checkbox"
                  checked={selected.has(file.path)}
                  onChange={() => onToggle(file.path)}
                />
                <Bar value={file.size} max={maxFile} />
                <span className="file-main">
                  <span className="file-name">{file.name}</span>
                  <span className="file-dir">{parentDir(file.path)}</span>
                </span>
                <span className="file-meta">
                  <span>{formatBytes(file.size)}</span>
                  <span className="muted">
                    {share(file.size)}% {t("ofTotal")}
                  </span>
                </span>
              </label>
            </li>
          ))}
        </ul>
      </section>

      <div className="two-col">
        <section className="panel">
          <div className="panel-title">{t("topFolders")}</div>
          <ul className="rank-list compact">
            {report.folders.slice(0, 30).map((folder) => (
              <li
                key={folder.path}
                onContextMenu={(e) => onContextMenu(e, folder.path, true)}
              >
                <div className="row">
                  <Bar value={folder.size} max={maxFolder} />
                  <span className="file-main">
                    <span className="file-name">{folder.name || folder.path}</span>
                    <span className="file-dir">{folder.path}</span>
                  </span>
                  <span className="file-meta">
                    <span>{formatBytes(folder.size)}</span>
                    <span className="muted">
                      {formatCount(folder.fileCount, locale)} {t("files")}
                    </span>
                  </span>
                </div>
              </li>
            ))}
          </ul>
        </section>

        <section className="panel">
          <div className="panel-title">{t("byType")}</div>
          <ul className="rank-list compact">
            {report.byExtension.slice(0, 30).map((stat) => (
              <li key={stat.ext || "(none)"}>
                <div className="row">
                  <Bar value={stat.size} max={maxExt} />
                  <span className="file-main">
                    <span className="file-name">{stat.ext ? `.${stat.ext}` : "—"}</span>
                  </span>
                  <span className="file-meta">
                    <span>{formatBytes(stat.size)}</span>
                    <span className="muted">
                      {formatCount(stat.fileCount, locale)} {t("files")}
                    </span>
                  </span>
                </div>
              </li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
}
