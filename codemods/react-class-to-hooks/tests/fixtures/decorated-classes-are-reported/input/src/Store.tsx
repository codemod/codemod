import React from "react";
import { observer } from "mobx-react";

@observer
export class Store extends React.Component<{ count: number }> {
  render() {
    return <span>{this.props.count}</span>;
  }
}
