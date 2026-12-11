import React, { Component } from 'react';

export default class Counter extends Component {
  state = { count: 0 };

  increment = () => {
    this.setState({ count: this.state.count + 1 });
    this.props.onChange(this.state.count);
  };

  render() {
    return <button onClick={this.increment}>{this.state.count}</button>;
  }
}
