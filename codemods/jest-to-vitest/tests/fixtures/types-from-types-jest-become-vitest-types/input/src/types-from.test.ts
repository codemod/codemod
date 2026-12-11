import { fetchUser } from "./api";

const fetchMock = fetchUser as jest.MockedFunction<typeof fetchUser>;
const onDone: jest.Mock<void, [string]> = jest.fn();
let spy: jest.SpyInstance;
const run = (...args: Parameters<jest.It>) => it(...args);

it("types", () => {
  spy = jest.spyOn(console, "warn");
  expect(fetchMock).toBeDefined();
  onDone("ok");
  run("nested", () => {});
});
