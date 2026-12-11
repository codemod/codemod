import React, { Component } from "react";

export default class Field extends Component {
  state = { value: "" };

  render() {
    return (
      <input value={this.state.value} onChange={(e) => this.setState({ value: e.target.value })} />
    );
  }
}
