import { invoke } from "@tauri-apps/api/core";
import { useStore } from "../../store/useStore";
import type { RetentionOption, AppSettings } from "../../types";
import styles from "./SettingsBar.module.css";

const RETENTION_OPTIONS: RetentionOption[] = [
  { label: "1天", value: 1 },
  { label: "3天", value: 3 },
  { label: "5天", value: 5 },
  { label: "7天", value: 7 },
  { label: "30天", value: 30 },
  { label: "永不过期", value: 0 },
];

export default function SettingsBar() {
  const settings = useStore((s) => s.settings);
  const setSettings = useStore((s) => s.setSettings);
  const items = useStore((s) => s.items);

  const handleRetentionChange = (value: number) => {
    const next: AppSettings = { ...settings, retention_days: value };
    setSettings(next);
    invoke("update_settings", { settings: next }).catch((e) =>
      console.error("Failed to save settings:", e),
    );
  };

  return (
    <div className={styles.bar}>
      <span className={styles.label}>&#x2699;</span>
      <select
        className={styles.select}
        value={settings.retention_days}
        onChange={(e) => handleRetentionChange(Number(e.target.value))}
      >
        {RETENTION_OPTIONS.map((opt) => (
          <option key={opt.value} value={opt.value}>
            有效期: {opt.label}
          </option>
        ))}
      </select>
      <span className={styles.count}>
        记录数: {items.length} / {settings.max_items}
      </span>
    </div>
  );
}
