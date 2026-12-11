import React from 'react';
import PropTypes from 'prop-types';

function Avatar(props) {
  return <img alt={props.name} src={props.url} />;
}

Avatar.displayName = 'Avatar';

Avatar.propTypes = {
  name: PropTypes.string,
  url: PropTypes.string,
};

export default Avatar;
