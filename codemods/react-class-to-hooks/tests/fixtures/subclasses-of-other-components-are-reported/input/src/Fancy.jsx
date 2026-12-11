import React from 'react';
import BaseButton from './BaseButton';

export default class FancyButton extends BaseButton {
  render() {
    return <button className="fancy">{this.props.children}</button>;
  }
}
