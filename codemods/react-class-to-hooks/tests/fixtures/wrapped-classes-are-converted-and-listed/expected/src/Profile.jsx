import React from 'react';
import { connect } from 'react-redux';

function Profile(props) {
  return <h1>{props.user.name}</h1>;
}

export default connect((state) => ({ user: state.user }))(Profile);
