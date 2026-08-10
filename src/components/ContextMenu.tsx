import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useI18n } from "../i18n";
import { parentDir } from "../format";

export interface MenuTarget {
  x: number;
  y: number;
  path: string;
  /** A folder row offers no "containing folder" — it *is* the folder. */
  isFolder?: boolean;
}

interface Props {
  target: MenuTarget | null;
  onClose: () => void;
  onReveal: (path: string) => void;
  onCopyPath: (path: string) => void;
}

/**
 * A DOM context menu rather than a native one.
 *
 * Tauri can build real OS menus, but they need a plugin, per-platform
 * positioning quirks and a separate theming story. For two items that never
 * leave the window, a styled div behaves identically everywhere and follows the
 * app's own light/dark palette.
 */
export function ContextMenu({ target, onClose, onReveal, onCopyPath }: Props) {
  const { t } = useI18n();
  const ref = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState({ x: 0, y: 0 });

  // Measure after mount, then flip the menu back inside the viewport. Doing it
  // in a layout effect avoids a frame where it hangs off the edge.
  useLayoutEffect(() => {
    if (!target || !ref.current) return;
    const { offsetWidth: w, offsetHeight: h } = ref.current;
    // The lower clamp matters when the menu is taller or wider than the window
    // itself: without it, flipping to stay inside pushes the menu off the top
    // or left edge instead, which is worse than overflowing the bottom.
    setPosition({
      x: Math.max(8, Math.min(target.x, window.innerWidth - w - 8)),
      y: Math.max(8, Math.min(target.y, window.innerHeight - h - 8)),
    });
  }, [target]);

  useEffect(() => {
    if (!target) return;

    // Dismissing on mousedown has to ignore presses on the menu itself. It
    // cannot be delegated to `stopPropagation` in a React handler: this
    // listener is on `window` in the capture phase, so it runs before React's
    // synthetic event reaches the item at all, and would close the menu -- and
    // unmount the button -- before its click could fire.
    const onPointerDown = (e: Event) => {
      if (ref.current?.contains(e.target as Node)) return;
      onClose();
    };
    const close = () => onClose();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };

    // Capture, so that dismissing the menu does not also toggle the checkbox
    // of whatever row was underneath.
    window.addEventListener("mousedown", onPointerDown, true);
    window.addEventListener("resize", close);
    window.addEventListener("keydown", onKey);
    // Any scroll moves the row out from under the menu, so close instead of
    // trying to follow it.
    window.addEventListener("scroll", close, true);
    return () => {
      window.removeEventListener("mousedown", onPointerDown, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("scroll", close, true);
    };
  }, [target, onClose]);

  if (!target) return null;

  const run = (action: (path: string) => void) => {
    action(target.path);
    onClose();
  };

  return (
    <div
      ref={ref}
      className="context-menu"
      role="menu"
      style={{ left: position.x, top: position.y }}
      onContextMenu={(e) => e.preventDefault()}
    >
      <div className="context-menu-path" title={target.path}>
        {target.isFolder ? target.path : parentDir(target.path)}
      </div>
      <button role="menuitem" onClick={() => run(onReveal)}>
        {t(target.isFolder ? "openFolder" : "revealInFolder")}
      </button>
      <button role="menuitem" onClick={() => run(onCopyPath)}>
        {t("copyPath")}
      </button>
    </div>
  );
}
