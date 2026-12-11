/**
 * @jest-environment ./my-environment.js
 */
import { expect, it } from "vitest";

it("runs in the custom environment", () => {
  expect(true).toBe(true);
});
