/**
 * @jest-environment @edge-runtime/jest-environment
 */
it("runs at the edge", () => {
  expect(typeof Response).toBe("function");
});
