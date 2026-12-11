import * as React from "react";

type Props = { pages: number };
type State = { page: number; error?: string };

export class Pager extends React.Component<Props, State> {
  state: State = { page: 1 };

  next = (): void => {
    if (this.state.page >= this.props.pages) {
      this.setState({ error: "No more pages" });
      return;
    }
    this.setState((prev) => ({ page: prev.page + 1 }));
  };

  render() {
    return (
      <nav>
        <button onClick={this.next}>Page {this.state.page}</button>
        {this.state.error}
      </nav>
    );
  }
}
