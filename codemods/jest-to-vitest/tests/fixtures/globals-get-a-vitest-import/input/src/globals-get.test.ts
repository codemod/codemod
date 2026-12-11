import { sum } from "./sum";

describe("sum", () => {
  beforeEach(() => {});

  test("adds", () => {
    expect(sum(1, 2)).toBe(3);
  });
});
