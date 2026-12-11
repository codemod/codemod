import React, { Component } from 'react';
import PropTypes from 'prop-types';

class Avatar extends Component {
  render() {
    return <img alt={this.props.name} src={this.props.url} />;
  }
}

Avatar.displayName = 'Avatar';

Avatar.propTypes = {
  name: PropTypes.string,
  url: PropTypes.string,
};

export default Avatar;
