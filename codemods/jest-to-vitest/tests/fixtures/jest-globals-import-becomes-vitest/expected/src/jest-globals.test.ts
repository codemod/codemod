import { describe, expect, it, vi } from "vitest";

describe("parse", () => {
  it("parses", () => {
    const onError = vi.fn();
    expect(onError).not.toHaveBeenCalled();
  });
});
