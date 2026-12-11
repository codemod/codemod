import React, { Component } from 'react';

export class Fast extends Component {
  shouldComponentUpdate(nextProps) {
    return nextProps.value !== this.props.value;
  }

  render() {
    return <span>{this.props.value}</span>;
  }
}

export class Derived extends Component {
  state = { value: null };

  static getDerivedStateFromProps(props, state) {
    return props.value === state.value ? null : { value: props.value };
  }

  render() {
    return <span>{this.state.value}</span>;
  }
}

export class Scroller extends Component {
  getSnapshotBeforeUpdate() {
    return window.scrollY;
  }

  componentDidUpdate(prevProps, prevState, scrollY) {
    window.scrollTo(0, scrollY);
  }

  render() {
    return <div>{this.props.children}</div>;
  }
}

export class Legacy extends Component {
  UNSAFE_componentWillReceiveProps(nextProps) {
    console.log(nextProps);
  }

  render() {
    return <div />;
  }
}
