import { describe, expect, it } from "vitest";
import { formatBytes } from "./format";

describe("formatBytes", () => {
  it("zeigt KB, MB und GB mit Komma", () => {
    expect(formatBytes(0)).toBe("0 KB");
    expect(formatBytes(300)).toBe("1 KB");
    expect(formatBytes(812 * 1024)).toBe("812 KB");
    expect(formatBytes(4.3 * 1024 * 1024)).toBe("4,3 MB");
    expect(formatBytes(1.25 * 1024 ** 3)).toBe("1,3 GB");
  });
});
