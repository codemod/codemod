/**
 * @vitest-environment edge-runtime
 */
import { expect, it } from "vitest";

it("runs at the edge", () => {
  expect(typeof Response).toBe("function");
});
