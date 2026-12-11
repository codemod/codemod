import React, { Component } from 'react';

export default class Modal extends Component {
  componentWillUnmount() {
    this.props.onClose();
  }

  render() {
    return <div role="dialog">{this.props.children}</div>;
  }
}
