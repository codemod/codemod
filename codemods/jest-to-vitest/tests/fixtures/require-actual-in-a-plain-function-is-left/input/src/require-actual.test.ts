function realConfig() {
  return jest.requireActual("./config");
}

it("uses the helper", () => {
  expect(realConfig()).toBeDefined();
});
