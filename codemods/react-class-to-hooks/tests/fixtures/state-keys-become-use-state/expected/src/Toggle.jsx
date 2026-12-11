import React, { useState } from 'react';

export default function Toggle() {
  const [on, setOn] = useState(false);
  const [clicks, setClicks] = useState(0);

  function handleClick() {
    setOn(!on);
    setClicks(clicks + 1);
  }

  return (
    <button onClick={handleClick}>
      {on ? 'On' : 'Off'} ({clicks})
    </button>
  );
}
