import { type ReactNode } from "react";

interface Props<T> {
  items: T[];
  renderItem: (item: T) => ReactNode;
}

export function List<T>(props: Props<T>) {
  return <ul>{props.items.map((item, i) => <li key={i}>{props.renderItem(item)}</li>)}</ul>;
}
