import React from "react";
import { fetchUser } from "./api";

interface Props {
  id: string;
}

interface State {
  name: string | null;
}

export class User extends React.Component<Props, State> {
  state: State = { name: null };

  componentDidMount() {
    fetchUser(this.props.id).then((user) => this.setState({ name: user.name }));
  }

  componentDidUpdate(prevProps: Props) {
    if (this.props.id !== prevProps.id) {
      fetchUser(this.props.id).then((user) => this.setState({ name: user.name }));
    }
  }

  render() {
    return <p>{this.state.name ?? "Loading"}</p>;
  }
}
