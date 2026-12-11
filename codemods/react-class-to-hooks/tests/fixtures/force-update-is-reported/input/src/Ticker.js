import React, { Component } from 'react';

export default class Ticker extends Component {
  tick = () => {
    this.forceUpdate();
  };

  render() {
    return <button onClick={this.tick}>{Date.now()}</button>;
  }
}
