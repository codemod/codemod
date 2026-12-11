import { describe, it, test } from "vitest";

describe.only("focused suite", () => {
  it.only("runs alone", () => {});
  it.skip("is skipped", () => {});
});

describe.skip("skipped suite", () => {
  test.skip("is skipped", () => {});
});
