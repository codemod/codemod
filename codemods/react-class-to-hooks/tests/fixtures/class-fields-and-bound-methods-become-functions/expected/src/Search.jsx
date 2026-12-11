import React, { useState } from 'react';

export function Search(props) {
  const [query, setQuery] = useState('');

  const handleChange = (event) => {
    setQuery(event.target.value);
  };

  function submit() {
    props.onSearch(query);
  }

  return (
    <form onSubmit={() => submit()}>
      <input value={query} onChange={handleChange} />
    </form>
  );
}
