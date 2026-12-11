import React from 'react';

class Accordion extends React.Component {
  state = { open: false, count: 0 };

  toggle = () => {
    this.setState((prevState) => ({ open: !prevState.open }));
  };

  bump = () => {
    this.setState(({ count }) => ({ count: count + 1 }));
  };

  render() {
    const { open, count } = this.state;
    return (
      <section>
        <h2 onClick={this.toggle}>Details {count}</h2>
        {open && <div onClick={this.bump}>{this.props.children}</div>}
      </section>
    );
  }
}

export default Accordion;
