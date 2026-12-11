import React from 'react';
import classNames from 'classnames';

const defaultProps = {
  tag: 'a',
};

function NavLink({
  className,
  active,
  tag: Tag = defaultProps.tag,
  ...attributes
}) {
  const classes = classNames(className, 'nav-link', { active });

  return <Tag {...attributes} className={classes} />;
}

export default NavLink;
