import React, { Component } from 'react';

export default class Logger extends Component {
  componentDidUpdate(prevProps) {
    if (prevProps.value !== this.props.value) {
      console.log('changed', prevProps.value, this.props.value);
    }
  }

  render() {
    return <span>{this.props.value}</span>;
  }
}
