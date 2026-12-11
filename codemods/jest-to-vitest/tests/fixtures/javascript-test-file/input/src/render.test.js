const { render } = require("./render");

jest.mock("./render");

test("renders", () => {
  render();
  expect(render).toHaveBeenCalledTimes(1);
});
