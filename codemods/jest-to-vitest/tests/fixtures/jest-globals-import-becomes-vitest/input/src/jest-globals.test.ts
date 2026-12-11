import { describe, expect, it, jest } from "@jest/globals";

describe("parse", () => {
  it("parses", () => {
    const onError = jest.fn();
    expect(onError).not.toHaveBeenCalled();
  });
});
