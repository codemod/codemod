import React, { Component } from 'react';

export default class Poller extends Component {
  componentDidMount() {
    this.interval = setInterval(() => this.props.onPoll(this.props.url), 5000);
  }

  componentWillUnmount() {
    clearInterval(this.interval);
  }

  render() {
    return null;
  }
}
