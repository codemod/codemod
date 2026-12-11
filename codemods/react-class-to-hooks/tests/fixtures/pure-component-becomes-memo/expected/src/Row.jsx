import React, { memo } from 'react';
import PropTypes from 'prop-types';

const Row = memo(function Row(props) {
  return <li>{props.label}</li>;
});

Row.propTypes = {
  label: PropTypes.string.isRequired,
};

export default Row;
