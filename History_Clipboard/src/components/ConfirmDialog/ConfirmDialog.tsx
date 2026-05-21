import { invoke } from "@tauri-apps/api/core";
import { useStore } from "../../store/useStore";
import styles from "./ConfirmDialog.module.css";

export default function ConfirmDialog() {
  const confirmTarget = useStore((s) => s.confirmTarget);
  const setConfirmTarget = useStore((s) => s.setConfirmTarget);
  const removeItem = useStore((s) => s.removeItem);

  if (confirmTarget === null) return null;

  const handleConfirm = async () => {
    try {
      await invoke("delete_item", { id: confirmTarget });
      removeItem(confirmTarget);
    } catch (e) {
      console.error("Delete failed:", e);
    }
    setConfirmTarget(null);
  };

  const handleCancel = () => setConfirmTarget(null);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") handleCancel();
  };

  return (
    <div className={styles.overlay} onClick={handleCancel}>
      <div
        className={styles.dialog}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={handleKeyDown}
      >
        <p className={styles.title}>确认删除</p>
        <p className={styles.body}>
          确定要删除这条记录吗？
          <br />
          此操作不可撤销。
        </p>
        <div className={styles.actions}>
          <button className={styles.cancel} onClick={handleCancel}>
            取消
          </button>
          <button className={styles.danger} onClick={handleConfirm}>
            确认删除
          </button>
        </div>
      </div>
    </div>
  );
}
