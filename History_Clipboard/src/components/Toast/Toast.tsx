import { useStore } from "../../store/useStore";
import styles from "./Toast.module.css";

export default function Toast() {
  const toast = useStore((s) => s.toast);

  if (!toast) return null;

  return <div className={styles.toast}>{toast}</div>;
}
