import { describe, expect, it } from "vitest";
import { isUpdateMode, shouldAutoInstall, showBanner } from "./update.svelte";
import type { UpdateInfo } from "./types";

const info = (canInstall: boolean): UpdateInfo => ({ version: "0.2.0", current: "0.1.0", notes: "", canInstall, url: "" });

describe("Updates", () => {
  it("installiert nur bei „Automatisch“, installierbar und ohne offene Mail", () => {
    expect(shouldAutoInstall("auto", info(true), false)).toBe(true);
    expect(shouldAutoInstall("auto", info(true), true)).toBe(false);
    expect(shouldAutoInstall("auto", info(false), false)).toBe(false);
    expect(shouldAutoInstall("notify", info(true), false)).toBe(false);
    expect(shouldAutoInstall("auto", null, false)).toBe(false);
  });

  it("zeigt den Hinweis je nach Modus", () => {
    expect(showBanner("notify", info(true), null)).toBe(true);
    expect(showBanner("notify", info(true), "0.2.0")).toBe(false);
    expect(showBanner("off", info(true), null)).toBe(false);
    expect(showBanner("auto", info(true), null)).toBe(false);
    expect(showBanner("auto", info(false), null)).toBe(true);
    expect(showBanner("notify", null, null)).toBe(false);
  });

  it("erkennt gültige Modi", () => {
    expect(isUpdateMode("auto")).toBe(true);
    expect(isUpdateMode("on")).toBe(false);
    expect(isUpdateMode(undefined)).toBe(false);
  });
});
