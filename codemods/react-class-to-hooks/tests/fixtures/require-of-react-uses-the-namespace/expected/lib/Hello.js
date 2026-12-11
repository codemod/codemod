const React = require('react');

function Hello(props) {
  const [greeted, setGreeted] = React.useState(false);

  return (
    <p onClick={() => setGreeted(true)}>
      {greeted ? 'Hi again' : 'Hello'}, {props.name}
    </p>
  );
}

module.exports = Hello;
