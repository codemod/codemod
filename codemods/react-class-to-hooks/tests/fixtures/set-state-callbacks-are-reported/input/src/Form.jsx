import React, { Component } from 'react';

export default class Form extends Component {
  state = { saved: false };

  save = () => {
    this.setState({ saved: true }, () => this.props.onSaved());
  };

  render() {
    return <button onClick={this.save}>{this.state.saved ? 'Saved' : 'Save'}</button>;
  }
}
