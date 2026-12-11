import { it, vi } from "vitest";

vi.setConfig({ testTimeout: 30000 });

it("waits", async () => {
  await new Promise((resolve) => setTimeout(resolve, 10));
});
