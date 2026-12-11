import React, { useRef } from "react";
import Field from "./Field";

export default function Form() {
  const field = useRef(null);

  const reset = () => {
    field.current.setState({ value: "" });
  };

  return (
    <form onReset={reset}>
      <Field ref={field} />
    </form>
  );
}
