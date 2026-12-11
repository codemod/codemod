import React, { Component } from 'react';

export class Search extends Component {
  state = { query: '' };

  handleChange = (event) => {
    this.setState({ query: event.target.value });
  };

  submit() {
    this.props.onSearch(this.state.query);
  }

  render() {
    return (
      <form onSubmit={() => this.submit()}>
        <input value={this.state.query} onChange={this.handleChange} />
      </form>
    );
  }
}
