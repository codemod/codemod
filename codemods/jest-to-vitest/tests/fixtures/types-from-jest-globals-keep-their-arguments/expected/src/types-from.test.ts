import { expect, it, vi, type Mock, type MockInstance } from "vitest";
import { fetchUser } from "./api";

const fetchMock = vi.fn() as Mock<typeof fetchUser>;
let spy: MockInstance<typeof console.warn>;

it("types", () => {
  spy = vi.spyOn(console, "warn");
  expect(fetchMock).toBeDefined();
});
