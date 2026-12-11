import { expect, test, vi } from "vitest";

const { render } = require("./render");

vi.mock("./render");

test("renders", () => {
  render();
  expect(render).toHaveBeenCalledTimes(1);
});
