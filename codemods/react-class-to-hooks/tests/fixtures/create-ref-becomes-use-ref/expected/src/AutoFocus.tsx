import React, { useRef, useEffect } from "react";

interface Props {
  label: string;
}

export default function AutoFocus(props: Props) {
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    input.current?.focus();
  }, []);

  return <input aria-label={props.label} ref={input} />;
}
