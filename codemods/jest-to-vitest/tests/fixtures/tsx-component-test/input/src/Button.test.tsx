import { render, screen } from "@testing-library/react";
import { Button } from "./Button";

it("calls onClick", () => {
  const onClick = jest.fn();
  render(<Button onClick={onClick}>Save</Button>);
  screen.getByText("Save").click();
  expect(onClick).toHaveBeenCalled();
});
