import { it } from "vitest";

jest.retryTimes(3);

it("isolates", () => {
  jest.isolateModules(() => {
    require("./setup");
  });
});

it("waits for done", (done) => {
  setTimeout(done, 10);
});
