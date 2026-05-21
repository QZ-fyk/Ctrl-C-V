import { invoke } from "@tauri-apps/api/core";
import { useStore } from "../../store/useStore";
import styles from "./CloseConfirm.module.css";

export default function CloseConfirm() {
  const closeDialogOpen = useStore((s) => s.closeDialogOpen);
  const setCloseDialogOpen = useStore((s) => s.setCloseDialogOpen);

  if (!closeDialogOpen) return null;

  const handleExit = () => {
    invoke("exit_app").catch(() => {
      window.close();
    });
  };

  const handleTray = () => {
    setCloseDialogOpen(false);
    invoke("hide_window").catch((e) => console.error("hide failed:", e));
  };

  const handleCancel = () => {
    setCloseDialogOpen(false);
  };

  return (
    <div className={styles.overlay} onClick={handleCancel}>
      <div
        className={styles.dialog}
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") handleCancel();
        }}
      >
        <p className={styles.title}>关闭 Ctrl C &amp; V</p>
        <p className={styles.body}>
          请选择关闭方式：
        </p>
        <div className={styles.actions}>
          <button className={styles.cancel} onClick={handleCancel}>
            取消
          </button>
          <button className={styles.tray} onClick={handleTray}>
            最小化到托盘
          </button>
          <button className={styles.exit} onClick={handleExit}>
            退出程序
          </button>
        </div>
      </div>
    </div>
  );
}
