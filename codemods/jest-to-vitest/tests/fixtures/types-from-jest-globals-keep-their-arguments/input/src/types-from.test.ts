import { expect, it, jest } from "@jest/globals";
import { fetchUser } from "./api";

const fetchMock = jest.fn() as jest.Mock<typeof fetchUser>;
let spy: jest.SpiedFunction<typeof console.warn>;

it("types", () => {
  spy = jest.spyOn(console, "warn");
  expect(fetchMock).toBeDefined();
});
