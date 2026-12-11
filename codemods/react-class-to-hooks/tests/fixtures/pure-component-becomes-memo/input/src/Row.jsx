import React, { PureComponent } from 'react';
import PropTypes from 'prop-types';

export default class Row extends PureComponent {
  static propTypes = {
    label: PropTypes.string.isRequired,
  };

  render() {
    return <li>{this.props.label}</li>;
  }
}
