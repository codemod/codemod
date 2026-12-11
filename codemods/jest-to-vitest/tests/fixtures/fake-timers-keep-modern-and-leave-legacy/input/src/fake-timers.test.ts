beforeEach(() => {
  jest.useFakeTimers("modern");
});

it("uses real timers in the end", () => {
  jest.useFakeTimers("legacy");
  jest.advanceTimersByTime(1000);
  jest.useRealTimers();
});
