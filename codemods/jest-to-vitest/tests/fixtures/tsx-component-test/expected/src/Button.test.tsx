import { render, screen } from "@testing-library/react";
import { Button } from "./Button";
import { expect, it, vi } from "vitest";

it("calls onClick", () => {
  const onClick = vi.fn();
  render(<Button onClick={onClick}>Save</Button>);
  screen.getByText("Save").click();
  expect(onClick).toHaveBeenCalled();
});
