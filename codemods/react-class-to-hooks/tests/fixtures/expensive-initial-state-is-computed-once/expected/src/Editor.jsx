import React, { useState } from 'react';
import { parseDocument } from './parse';

export default function Editor(props) {
  const [doc] = useState(() => parseDocument(props.source));
  const [dirty, setDirty] = useState(false);

  return (
    <textarea
      defaultValue={doc.text}
      onChange={() => setDirty(true)}
      data-dirty={dirty}
    />
  );
}
