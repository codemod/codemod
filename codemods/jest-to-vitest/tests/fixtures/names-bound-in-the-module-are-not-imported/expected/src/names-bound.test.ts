import { expect } from "chai";

function test(name: string, run: () => void) {
  run();
}

test("uses the local helper", () => {
  expect(1).to.equal(1);
});
