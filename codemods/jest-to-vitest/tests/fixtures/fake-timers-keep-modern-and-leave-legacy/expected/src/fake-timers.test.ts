import { beforeEach, it, vi } from "vitest";

beforeEach(() => {
  vi.useFakeTimers();
});

it("uses real timers in the end", () => {
  jest.useFakeTimers("legacy");
  vi.advanceTimersByTime(1000);
  vi.useRealTimers();
});
