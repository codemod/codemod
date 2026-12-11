jest.setTimeout(30000);

it("waits", async () => {
  await new Promise((resolve) => setTimeout(resolve, 10));
});
