import React from 'react';

class Badge extends React.Component {
  render() {
    return (
      <span className={`badge badge-${this.props.color}`} style={this.props.style}>
        {this.props.children}
      </span>
    );
  }
}

Badge.defaultProps = {
  color: 'secondary',
  style: { display: 'inline-block' },
};

export default Badge;
