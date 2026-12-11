import React, { useState, useRef, useEffect } from 'react';

export default function Clock() {
  const [now, setNow] = useState(() => new Date());

  const timer = useRef();

  useEffect(() => {
    timer.current = setInterval(() => setNow(new Date()), 1000);
    return () => {
      clearInterval(timer.current);
    };
  }, []);

  return <time>{now.toLocaleTimeString()}</time>;
}
