import React, { Component } from 'react';
import { ThemeContext } from './theme';

export default class ThemedButton extends Component {
  static contextType = ThemeContext;

  render() {
    return <button style={{ background: this.context.background }} {...this.props} />;
  }
}
