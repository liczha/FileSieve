import { useEffect, useState } from "react";
import { useI18n } from "../i18n";
import { formatBytes, formatCount } from "../format";
import type { DeleteMode } from "../types";

interface Props {
  open: boolean;
  count: number;
  bytes: number;
  mode: DeleteMode;
  dryRun: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}

/**
 * Confirmation gate. Permanent deletion additionally requires typing DELETE --
 * the one action in the app with no way back deserves more than a reflexive
 * click on the same button the user has already pressed ten times.
 */
export function ConfirmDialog({
  open,
  count,
  bytes,
  mode,
  dryRun,
  onCancel,
  onConfirm,
}: Props) {
  const { t, locale } = useI18n();
  const [typed, setTyped] = useState("");

  useEffect(() => {
    if (open) setTyped("");
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onCancel]);

  if (!open) return null;

  const needsTyping = mode === "permanent" && !dryRun;
  const body = dryRun
    ? t("confirmDryRun", { count: formatCount(count, locale), size: formatBytes(bytes) })
    : mode === "trash"
      ? t("confirmBodyTrash", { count: formatCount(count, locale), size: formatBytes(bytes) })
      : t("confirmBodyPermanent", {
          count: formatCount(count, locale),
          size: formatBytes(bytes),
        });

  return (
    <div className="modal-backdrop" onClick={onCancel}>
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        onClick={(e) => e.stopPropagation()}
      >
        <h2>{t("confirmTitle")}</h2>
        <p className={needsTyping ? "danger" : ""}>{body}</p>

        {needsTyping && (
          <label className="field">
            <span>{t("confirmTypeToProceed")}</span>
            <input
              autoFocus
              value={typed}
              onChange={(e) => setTyped(e.target.value)}
              placeholder="DELETE"
            />
          </label>
        )}

        <div className="modal-actions">
          <button className="btn btn-ghost" onClick={onCancel}>
            {t("cancel")}
          </button>
          <button
            className={`btn ${needsTyping ? "btn-danger" : "btn-primary"}`}
            disabled={needsTyping && typed !== "DELETE"}
            onClick={onConfirm}
          >
            {t("confirm")}
          </button>
        </div>
      </div>
    </div>
  );
}
