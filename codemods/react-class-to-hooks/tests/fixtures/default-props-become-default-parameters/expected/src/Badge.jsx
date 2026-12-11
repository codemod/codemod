import React from 'react';

function Badge({ color = 'secondary', style = defaultProps.style, children }) {
  return (
    <span className={`badge badge-${color}`} style={style}>
      {children}
    </span>
  );
}

const defaultProps = {
  color: 'secondary',
  style: { display: 'inline-block' },
};

export default Badge;
