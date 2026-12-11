import React, { Component } from 'react';

export default class TextInput extends Component {
  input = React.createRef();

  focus() {
    this.input.current.focus();
  }

  render() {
    return <input ref={this.input} {...this.props} />;
  }
}
