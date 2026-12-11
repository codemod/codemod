import { Component, type ReactNode } from "react";

interface Props<T> {
  items: T[];
  renderItem: (item: T) => ReactNode;
}

export class List<T> extends Component<Props<T>> {
  render() {
    return <ul>{this.props.items.map((item, i) => <li key={i}>{this.props.renderItem(item)}</li>)}</ul>;
  }
}
