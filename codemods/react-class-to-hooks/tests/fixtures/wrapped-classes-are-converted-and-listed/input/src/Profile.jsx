import React from 'react';
import { connect } from 'react-redux';

class Profile extends React.Component {
  render() {
    return <h1>{this.props.user.name}</h1>;
  }
}

export default connect((state) => ({ user: state.user }))(Profile);
