import { useMemo, useState } from "react";
import { useI18n } from "../i18n";
import type { StringKey } from "../i18n/en";
import { formatBytes, formatCount, formatDate, parentDir } from "../format";
import type {
  Combine,
  Dimension,
  DuplicateGroup,
  DuplicateReport,
  KeepRule,
} from "../types";

const DIMENSIONS: { id: Dimension; label: StringKey; help: StringKey }[] = [
  { id: "content", label: "dimContent", help: "dimContentHelp" },
  { id: "nameNormalized", label: "dimNameNormalized", help: "dimNameNormalizedHelp" },
  { id: "name", label: "dimName", help: "dimNameHelp" },
  { id: "nameNoExt", label: "dimNameNoExt", help: "dimNameNoExtHelp" },
  { id: "size", label: "dimSize", help: "dimSizeHelp" },
  { id: "imageSimilar", label: "dimImageSimilar", help: "dimImageSimilarHelp" },
];

const DIMENSION_LABEL: Record<Dimension, StringKey> = {
  content: "dimContent",
  name: "dimName",
  nameNormalized: "dimNameNormalized",
  nameNoExt: "dimNameNoExt",
  size: "dimSize",
  imageSimilar: "dimImageSimilar",
};

const KEEP_RULES: { id: Exclude<KeepRule, object>; label: StringKey }[] = [
  { id: "newest", label: "keepNewest" },
  { id: "oldest", label: "keepOldest" },
  { id: "shortestPath", label: "keepShortestPath" },
  { id: "longestPath", label: "keepLongestPath" },
  { id: "firstAlphabetical", label: "keepFirstAlphabetical" },
];

/** Groups rendered at once; more are revealed on demand. */
const PAGE = 50;

interface Props {
  dimensions: Dimension[];
  combine: Combine;
  imageThreshold: number;
  onSettingsChange: (next: {
    dimensions: Dimension[];
    combine: Combine;
    imageThreshold: number;
  }) => void;
  report: DuplicateReport | null;
  busy: boolean;
  hasScan: boolean;
  onRun: () => void;
  selected: Set<string>;
  onToggle: (path: string) => void;
  onAutoSelect: (rule: KeepRule) => void;
  onClearSelection: () => void;
  onContextMenu: (e: React.MouseEvent, path: string) => void;
}

export function DuplicatesView(props: Props) {
  const { t, locale } = useI18n();
  const [keepRule, setKeepRule] = useState<Exclude<KeepRule, object>>("newest");
  const [visible, setVisible] = useState(PAGE);

  const toggleDimension = (id: Dimension) => {
    const next = props.dimensions.includes(id)
      ? props.dimensions.filter((d) => d !== id)
      : [...props.dimensions, id];
    props.onSettingsChange({
      dimensions: next,
      combine: props.combine,
      imageThreshold: props.imageThreshold,
    });
  };

  const groups = props.report?.groups ?? [];
  const shown = useMemo(() => groups.slice(0, visible), [groups, visible]);

  return (
    <div className="view">
      <section className="panel">
        <div className="panel-title">{t("dimensions")}</div>
        <div className="dimension-grid">
          {DIMENSIONS.map((dim) => (
            <label
              key={dim.id}
              className={`dimension ${props.dimensions.includes(dim.id) ? "on" : ""}`}
            >
              <input
                type="checkbox"
                checked={props.dimensions.includes(dim.id)}
                onChange={() => toggleDimension(dim.id)}
              />
              <span className="dimension-label">{t(dim.label)}</span>
              <span className="dimension-help">{t(dim.help)}</span>
            </label>
          ))}
        </div>

        <div className="scan-row wrap">
          <label className="field">
            <span>{t("combine")}</span>
            <select
              value={props.combine}
              onChange={(e) =>
                props.onSettingsChange({
                  dimensions: props.dimensions,
                  combine: e.target.value as Combine,
                  imageThreshold: props.imageThreshold,
                })
              }
            >
              <option value="any">{t("combineAny")}</option>
              <option value="all">{t("combineAll")}</option>
            </select>
          </label>

          {props.dimensions.includes("imageSimilar") && (
            <label className="field">
              <span>
                {t("imageThreshold")}: {props.imageThreshold}
              </span>
              <input
                type="range"
                min={0}
                max={20}
                value={props.imageThreshold}
                onChange={(e) =>
                  props.onSettingsChange({
                    dimensions: props.dimensions,
                    combine: props.combine,
                    imageThreshold: Number(e.target.value),
                  })
                }
              />
              <small className="muted">{t("imageThresholdHelp")}</small>
            </label>
          )}

          <button
            className="btn btn-primary"
            onClick={props.onRun}
            disabled={props.busy || !props.hasScan || props.dimensions.length === 0}
          >
            {props.busy ? t("analyzing") : t("findDuplicates")}
          </button>
        </div>
      </section>

      {!props.hasScan && <p className="empty">{t("noScanYet")}</p>}

      {props.report && (
        <>
          <section className="panel results-bar">
            <div className="stats">
              <strong>{formatCount(props.report.totalGroups, locale)}</strong> {t("groups")}
              <span className="dot">·</span>
              <strong>{formatCount(props.report.totalFiles, locale)}</strong>{" "}
              {t("duplicateFiles")}
              <span className="dot">·</span>
              <strong className="accent">{formatBytes(props.report.totalReclaimable)}</strong>{" "}
              {t("reclaimable")}
            </div>
            <div className="scan-row">
              <label className="field inline">
                <span>{t("keepRule")}</span>
                <select
                  value={keepRule}
                  onChange={(e) =>
                    setKeepRule(e.target.value as Exclude<KeepRule, object>)
                  }
                >
                  {KEEP_RULES.map((rule) => (
                    <option key={rule.id} value={rule.id}>
                      {t(rule.label)}
                    </option>
                  ))}
                </select>
              </label>
              <button className="btn" onClick={() => props.onAutoSelect(keepRule)}>
                {t("autoSelect")}
              </button>
              <button className="btn btn-ghost" onClick={props.onClearSelection}>
                {t("clearSelection")}
              </button>
            </div>
          </section>

          {groups.length === 0 && <p className="empty">{t("noDuplicates")}</p>}

          <div className="groups">
            {shown.map((group) => (
              <GroupCard
                key={group.id}
                group={group}
                selected={props.selected}
                onToggle={props.onToggle}
                onContextMenu={props.onContextMenu}
              />
            ))}
          </div>

          {visible < groups.length && (
            <button className="btn btn-ghost more" onClick={() => setVisible((v) => v + PAGE)}>
              +{Math.min(PAGE, groups.length - visible)} / {formatCount(groups.length, locale)}
            </button>
          )}
        </>
      )}
    </div>
  );
}

function GroupCard({
  group,
  selected,
  onToggle,
  onContextMenu,
}: {
  group: DuplicateGroup;
  selected: Set<string>;
  onToggle: (path: string) => void;
  onContextMenu: (e: React.MouseEvent, path: string) => void;
}) {
  const { t, locale } = useI18n();
  const reasons = group.reason.split(",") as Dimension[];

  return (
    <section className="group">
      <header className="group-head">
        <div className="group-reasons">
          <span className="muted">{t("matchedOn")}:</span>
          {reasons.map((r) => (
            <span key={r} className="tag">
              {t(DIMENSION_LABEL[r] ?? "dimContent")}
            </span>
          ))}
        </div>
        <div className="group-reclaim">
          {formatBytes(group.reclaimable)} {t("reclaimable")}
        </div>
      </header>

      <ul className="file-list">
        {group.files.map((file) => {
          const isHardlink = group.hardlinked.includes(file.id);
          return (
            <li
              key={file.path}
              className={selected.has(file.path) ? "picked" : ""}
              onContextMenu={(e) => onContextMenu(e, file.path)}
            >
              <label>
                <input
                  type="checkbox"
                  checked={selected.has(file.path)}
                  disabled={isHardlink}
                  onChange={() => onToggle(file.path)}
                />
                <span className="file-main">
                  <span className="file-name">{file.name}</span>
                  {isHardlink && (
                    <span className="tag warn" title={t("hardlinkHelp")}>
                      {t("hardlink")}
                    </span>
                  )}
                  <span className="file-dir">{parentDir(file.path)}</span>
                </span>
                <span className="file-meta">
                  <span>{formatBytes(file.size)}</span>
                  <span className="muted">
                    {t("modified")} {formatDate(file.modifiedMs, locale)}
                  </span>
                </span>
              </label>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
