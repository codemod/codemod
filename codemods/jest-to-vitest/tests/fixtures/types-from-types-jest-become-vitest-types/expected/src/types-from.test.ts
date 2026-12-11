import { fetchUser } from "./api";
import { expect, it, vi, type Mock, type MockInstance, type MockedFunction } from "vitest";

const fetchMock = fetchUser as MockedFunction<typeof fetchUser>;
const onDone: Mock<(...args: [string]) => void> = vi.fn();
let spy: MockInstance;
const run = (...args: Parameters<typeof it>) => it(...args);

it("types", () => {
  spy = vi.spyOn(console, "warn");
  expect(fetchMock).toBeDefined();
  onDone("ok");
  run("nested", () => {});
});
