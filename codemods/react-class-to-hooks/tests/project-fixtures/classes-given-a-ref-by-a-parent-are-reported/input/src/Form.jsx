import React, { Component } from "react";
import Field from "./Field";

export default class Form extends Component {
  field = React.createRef();

  reset = () => {
    this.field.current.setState({ value: "" });
  };

  render() {
    return (
      <form onReset={this.reset}>
        <Field ref={this.field} />
      </form>
    );
  }
}
