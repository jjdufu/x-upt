import { describe, expect, it, vi } from "vitest";

import { canProgrammaticallyFocus, initActivityMonitor } from "../composables/activity";

describe("activity focus guard", () => {
  it("blocks programmatic focus when document is not focused or hidden", () => {
    initActivityMonitor();
    const el = document.createElement("input");
    document.body.appendChild(el);

    const hasFocusSpy = vi.spyOn(document, "hasFocus").mockReturnValue(false);
    expect(canProgrammaticallyFocus()).toBe(false);
    el.focus();
    expect(document.activeElement).not.toBe(el);

    hasFocusSpy.mockReturnValue(true);
    expect(canProgrammaticallyFocus()).toBe(true);
    el.focus();
    expect(document.activeElement).toBe(el);

    hasFocusSpy.mockRestore();
    el.remove();
  });
});
