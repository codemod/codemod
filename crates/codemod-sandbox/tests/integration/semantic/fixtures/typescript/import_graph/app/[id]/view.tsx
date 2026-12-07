import { all } from "../[...rest]/all";
export type Config = typeof import("../config");
export const View = (props: { id: string }) => (
  <span>
    {props.id}
    {all}
  </span>
);
