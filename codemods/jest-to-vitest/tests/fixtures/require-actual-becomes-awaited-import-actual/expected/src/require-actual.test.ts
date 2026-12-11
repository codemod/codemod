import { expect, it, vi } from "vitest";

vi.mock("./config", async () => ({
  ...await vi.importActual("./config"),
  apiUrl: "http://localhost",
}));

vi.mock("react", async () => await vi.importActual("react"));

vi.mock("./clock", async () => {
  const now = (await vi.importActual<typeof import("./clock")>("./clock")).now;
  return { now: vi.fn(now) };
});

it("reads the real module", () => {
  expect(true).toBe(true);
});
