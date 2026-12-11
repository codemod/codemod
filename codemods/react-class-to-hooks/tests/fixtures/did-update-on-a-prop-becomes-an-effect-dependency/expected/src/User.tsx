import React, { useState, useEffect } from "react";
import { fetchUser } from "./api";

interface Props {
  id: string;
}

interface State {
  name: string | null;
}

export function User(props: Props) {
  const [name, setName] = useState<string | null>(null);

  useEffect(() => {
    fetchUser(props.id).then((user) => setName(user.name));
  }, [props.id]);

  return <p>{name ?? "Loading"}</p>;
}
