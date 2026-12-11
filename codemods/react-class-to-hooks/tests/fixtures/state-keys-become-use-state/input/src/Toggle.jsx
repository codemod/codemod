import React, { Component } from 'react';

export default class Toggle extends Component {
  constructor(props) {
    super(props);
    this.state = { on: false, clicks: 0 };
    this.handleClick = this.handleClick.bind(this);
  }

  handleClick() {
    this.setState({ on: !this.state.on, clicks: this.state.clicks + 1 });
  }

  render() {
    return (
      <button onClick={this.handleClick}>
        {this.state.on ? 'On' : 'Off'} ({this.state.clicks})
      </button>
    );
  }
}
