import React, { Component } from 'react';

export default class Clock extends Component {
  state = { now: new Date() };

  componentDidMount() {
    this.timer = setInterval(() => this.setState({ now: new Date() }), 1000);
  }

  componentWillUnmount() {
    clearInterval(this.timer);
  }

  render() {
    return <time>{this.state.now.toLocaleTimeString()}</time>;
  }
}
