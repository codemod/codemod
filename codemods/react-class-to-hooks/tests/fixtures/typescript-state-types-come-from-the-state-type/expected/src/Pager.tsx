import * as React from "react";

type Props = { pages: number };
type State = { page: number; error?: string };

export function Pager(props: Props) {
  const [page, setPage] = React.useState<number>(1);
  const [error, setError] = React.useState<State["error"]>();

  const next = (): void => {
    if (page >= props.pages) {
      setError("No more pages");
      return;
    }
    setPage((prevPage) => prevPage + 1);
  };

  return (
    <nav>
      <button onClick={next}>Page {page}</button>
      {error}
    </nav>
  );
}
