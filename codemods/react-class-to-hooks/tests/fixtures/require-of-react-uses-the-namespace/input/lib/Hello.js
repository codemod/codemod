const React = require('react');

class Hello extends React.Component {
  state = { greeted: false };

  render() {
    return (
      <p onClick={() => this.setState({ greeted: true })}>
        {this.state.greeted ? 'Hi again' : 'Hello'}, {this.props.name}
      </p>
    );
  }
}

module.exports = Hello;
