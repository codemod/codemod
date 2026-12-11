import React, { Component } from 'react';
import { parseDocument } from './parse';

export default class Editor extends Component {
  constructor(props) {
    super(props);
    this.state = { doc: parseDocument(props.source), dirty: false };
  }

  render() {
    return (
      <textarea
        defaultValue={this.state.doc.text}
        onChange={() => this.setState({ dirty: true })}
        data-dirty={this.state.dirty}
      />
    );
  }
}
