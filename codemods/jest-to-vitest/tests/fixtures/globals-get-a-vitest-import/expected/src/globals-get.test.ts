import { sum } from "./sum";
import { beforeEach, describe, expect, test } from "vitest";

describe("sum", () => {
  beforeEach(() => {});

  test("adds", () => {
    expect(sum(1, 2)).toBe(3);
  });
});
