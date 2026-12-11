/**
 * @jest-environment ./my-environment.js
 */
it("runs in the custom environment", () => {
  expect(true).toBe(true);
});
