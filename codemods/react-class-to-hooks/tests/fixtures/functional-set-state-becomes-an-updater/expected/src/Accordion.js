import React, { useState } from 'react';

function Accordion(props) {
  const [open, setOpen] = useState(false);
  const [count, setCount] = useState(0);

  const toggle = () => {
    setOpen((prevOpen) => !prevOpen);
  };

  const bump = () => {
    setCount((prevCount) => prevCount + 1);
  };

  return (
    <section>
      <h2 onClick={toggle}>Details {count}</h2>
      {open && <div onClick={bump}>{props.children}</div>}
    </section>
  );
}

export default Accordion;
