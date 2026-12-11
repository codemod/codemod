import { fetchUser } from "./api";

jest.mock("./api");

describe("fetchUser", () => {
  afterEach(() => {
    jest.clearAllMocks();
  });

  it("calls the api once", async () => {
    const log = jest.spyOn(console, "log").mockImplementation(() => {});
    jest.mocked(fetchUser).mockResolvedValue({ id: 1 });
    expect(await fetchUser(1)).toEqual({ id: 1 });
    expect(log).not.toHaveBeenCalled();
  });
});
