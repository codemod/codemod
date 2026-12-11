import { beforeEach, expect, it } from "vitest";

let createKey: () => string;

beforeEach(() => {
  createKey = require("./utils").createKey;
});

it("makes keys", () => {
  expect(createKey()).toMatch(/^key/);
});
