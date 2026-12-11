import { expect } from "vitest";
import { sum } from "./sum";

it("adds", () => {
  const add = jest.fn(sum);
  expect(add(1, 2)).toBe(3);
});
