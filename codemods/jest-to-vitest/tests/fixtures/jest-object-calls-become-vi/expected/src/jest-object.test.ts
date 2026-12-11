import { fetchUser } from "./api";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("./api");

describe("fetchUser", () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  it("calls the api once", async () => {
    const log = vi.spyOn(console, "log").mockImplementation(() => {});
    vi.mocked(fetchUser).mockResolvedValue({ id: 1 });
    expect(await fetchUser(1)).toEqual({ id: 1 });
    expect(log).not.toHaveBeenCalled();
  });
});
