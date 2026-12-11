import React from 'react';
import classNames from 'classnames';

const defaultProps = {
  tag: 'a',
};

class NavLink extends React.Component {
  render() {
    let { className, active, tag: Tag, ...attributes } = this.props;

    const classes = classNames(className, 'nav-link', { active });

    return <Tag {...attributes} className={classes} />;
  }
}

NavLink.defaultProps = defaultProps;

export default NavLink;
