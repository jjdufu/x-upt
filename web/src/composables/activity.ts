import { ref } from "vue";

export const isPageVisible = ref<boolean>(
  typeof document === "undefined"
    ? true
    : !document.hidden && document.visibilityState === "visible",
);

export const isWindowFocused = ref<boolean>(
  typeof document === "undefined"
    ? true
    : !document.hidden &&
        document.visibilityState === "visible" &&
        document.hasFocus(),
);

let listenersAttached = false;
let focusPatched = false;

export function canProgrammaticallyFocus(): boolean {
  if (typeof document === "undefined") return false;
  return (
    !document.hidden &&
    document.visibilityState === "visible" &&
    document.hasFocus()
  );
}

function syncActivityState(): void {
  if (typeof document === "undefined") return;
  isPageVisible.value =
    !document.hidden && document.visibilityState === "visible";
  isWindowFocused.value = isPageVisible.value && document.hasFocus();
}

function installBackgroundFocusGuard(): void {
  if (focusPatched || typeof HTMLElement === "undefined") return;
  focusPatched = true;

  const origHtmlFocus = HTMLElement.prototype.focus;
  HTMLElement.prototype.focus = function guardedHtmlFocus(
    options?: FocusOptions,
  ): void {
    if (!canProgrammaticallyFocus()) return;
    origHtmlFocus.call(this, options);
  };

  if (typeof SVGElement !== "undefined" && typeof SVGElement.prototype.focus === "function") {
    const origSvgFocus = SVGElement.prototype.focus;
    SVGElement.prototype.focus = function guardedSvgFocus(
      options?: FocusOptions,
    ): void {
      if (!canProgrammaticallyFocus()) return;
      origSvgFocus.call(this, options);
    };
  }
}

export function initActivityMonitor(): void {
  if (typeof window === "undefined") return;
  installBackgroundFocusGuard();
  if (listenersAttached) return;
  listenersAttached = true;
  syncActivityState();
  document.addEventListener("visibilitychange", syncActivityState, {
    passive: true,
  });
  window.addEventListener("focus", syncActivityState, { passive: true });
  window.addEventListener("blur", syncActivityState, { passive: true });
  window.addEventListener("pageshow", syncActivityState, { passive: true });
  window.addEventListener("pagehide", syncActivityState, { passive: true });
}
