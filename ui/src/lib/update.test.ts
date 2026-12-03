import { describe, expect, it } from "vitest";
import { isUpdateMode, shouldAutoDownload, showBanner } from "./update.svelte";
import type { UpdateInfo } from "./types";

const info = (canInstall: boolean): UpdateInfo => ({ version: "0.2.0", current: "0.1.0", notes: "", canInstall, url: "" });

describe("Updates", () => {
  it("lädt nur bei „Automatisch“ und installierbar, und nur einmal je Version", () => {
    expect(shouldAutoDownload("auto", info(true), null)).toBe(true);
    expect(shouldAutoDownload("auto", info(true), "0.2.0")).toBe(false);
    expect(shouldAutoDownload("auto", info(false), null)).toBe(false);
    expect(shouldAutoDownload("notify", info(true), null)).toBe(false);
    expect(shouldAutoDownload("auto", null, null)).toBe(false);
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
