import { expect, it } from "vitest";

function realConfig() {
  return jest.requireActual("./config");
}

it("uses the helper", () => {
  expect(realConfig()).toBeDefined();
});
