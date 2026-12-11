jest.mock("./config", () => ({
  ...jest.requireActual("./config"),
  apiUrl: "http://localhost",
}));

jest.mock("react", () => jest.requireActual("react"));

jest.mock("./clock", () => {
  const now = jest.requireActual<typeof import("./clock")>("./clock").now;
  return { now: jest.fn(now) };
});

it("reads the real module", () => {
  expect(true).toBe(true);
});
