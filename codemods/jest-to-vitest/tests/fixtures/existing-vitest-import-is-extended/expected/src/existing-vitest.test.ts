import { expect, it, vi } from "vitest";
import { sum } from "./sum";

it("adds", () => {
  const add = vi.fn(sum);
  expect(add(1, 2)).toBe(3);
});
