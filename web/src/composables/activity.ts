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
let windowBlurred = false;

export function canProgrammaticallyFocus(): boolean {
  if (typeof document === "undefined") return false;
  return (
    !windowBlurred &&
    !document.hidden &&
    document.visibilityState === "visible" &&
    document.hasFocus()
  );
}

function handleWindowBlur(): void {
  windowBlurred = true;
  syncActivityState();
}

function handleWindowFocus(): void {
  windowBlurred = false;
  syncActivityState();
}

function syncActivityState(): void {
  if (typeof document === "undefined") return;
  isPageVisible.value =
    !document.hidden && document.visibilityState === "visible";
  isWindowFocused.value =
    !windowBlurred && isPageVisible.value && document.hasFocus();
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

  if (typeof window !== "undefined" && typeof window.focus === "function") {
    const origWindowFocus = window.focus.bind(window);
    try {
      window.focus = function guardedWindowFocus(): void {
        if (!canProgrammaticallyFocus()) return;
        origWindowFocus();
      };
    } catch {
      // Ignore read-only window.focus environments
    }
  }

  if (
    typeof Element !== "undefined" &&
    typeof Element.prototype.scrollIntoView === "function"
  ) {
    const origScrollIntoView = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function guardedScrollIntoView(
      arg?: boolean | ScrollIntoViewOptions,
    ): void {
      if (!canProgrammaticallyFocus()) return;
      origScrollIntoView.call(this, arg);
    };
  }

  if (
    typeof HTMLDialogElement !== "undefined" &&
    typeof HTMLDialogElement.prototype.showModal === "function"
  ) {
    const origShowModal = HTMLDialogElement.prototype.showModal;
    HTMLDialogElement.prototype.showModal = function guardedShowModal(): void {
      if (!canProgrammaticallyFocus()) return;
      origShowModal.call(this);
    };
  }
}

export function initActivityMonitor(): void {
  if (typeof window === "undefined") return;
  installBackgroundFocusGuard();
  if (listenersAttached) return;
  listenersAttached = true;
  windowBlurred = false;
  syncActivityState();
  document.addEventListener("visibilitychange", syncActivityState, {
    passive: true,
  });
  window.addEventListener("focus", handleWindowFocus, { passive: true });
  window.addEventListener("blur", handleWindowBlur, { passive: true });
  window.addEventListener("pageshow", handleWindowFocus, { passive: true });
  window.addEventListener("pagehide", handleWindowBlur, { passive: true });
}
