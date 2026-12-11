import React, { Component } from 'react';
import ReactDOM from 'react-dom';

export default class Measure extends Component {
  componentDidMount() {
    this.props.onMeasure(ReactDOM.findDOMNode(this).getBoundingClientRect());
  }

  render() {
    return <div>{this.props.children}</div>;
  }
}
