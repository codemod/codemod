import React, { Component, createRef } from "react";

interface Props {
  label: string;
}

export default class AutoFocus extends Component<Props> {
  private input = createRef<HTMLInputElement>();

  componentDidMount() {
    this.input.current?.focus();
  }

  render() {
    return <input aria-label={this.props.label} ref={this.input} />;
  }
}
