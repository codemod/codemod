import styles from "./page.module.css";
import { View } from "../[id]/view";
type Props = import("../types").Props;
export default function Page(props: Props) {
  return (
    <div className={styles.box}>
      <View id={props.id} />
    </div>
  );
}
