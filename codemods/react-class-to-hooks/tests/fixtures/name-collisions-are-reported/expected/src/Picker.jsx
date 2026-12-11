import React, { Component } from 'react';

export default class Picker extends Component {
  state = { selected: null };

  choose = (item) => {
    const selected = item.id;
    this.setState({ selected });
  };

  render() {
    return <ul>{this.props.items.map((item) => <li key={item.id} onClick={() => this.choose(item)}>{item.name}</li>)}</ul>;
  }
}
