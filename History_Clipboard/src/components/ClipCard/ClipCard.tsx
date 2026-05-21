import { useState } from "react";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import type { ClipItem } from "../../types";
import { useStore } from "../../store/useStore";
import styles from "./ClipCard.module.css";

interface Props {
  item: ClipItem;
}

const TYPE_LABELS: Record<number, string> = {
  0: "纯文本",
  1: "富文本",
  2: "图片",
};

export default function ClipCard({ item }: Props) {
  const togglePinInStore = useStore((s) => s.togglePinInStore);
  const updateNoteInStore = useStore((s) => s.updateNoteInStore);
  const toggleKeepForeverInStore = useStore((s) => s.toggleKeepForeverInStore);
  const setConfirmTarget = useStore((s) => s.setConfirmTarget);
  const showToast = useStore((s) => s.showToast);

  const [editingNote, setEditingNote] = useState(false);
  const [noteDraft, setNoteDraft] = useState(item.note || "");

  const handleCardClick = async () => {
    if (editingNote) return;
    try {
      await invoke("restore_clipboard", { id: item.id });
      showToast("已恢复到剪贴板");
    } catch (e) {
      console.error("Restore failed:", e);
    }
  };

  const handlePin = async (e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await invoke("toggle_pin", { id: item.id });
      togglePinInStore(item.id);
    } catch (e) {
      console.error("Toggle pin failed:", e);
    }
  };

  const handleDelete = (e: React.MouseEvent) => {
    e.stopPropagation();
    setConfirmTarget(item.id);
  };

  const handleKeepForever = async (e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await invoke("toggle_keep_forever", { id: item.id });
      toggleKeepForeverInStore(item.id);
    } catch (e) {
      console.error("Toggle keep forever failed:", e);
    }
  };

  const handleNoteClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    setNoteDraft(item.note || "");
    setEditingNote(true);
  };

  const handleNoteSave = async () => {
    const text = noteDraft.trim();
    try {
      await invoke("update_note", { id: item.id, note: text });
      updateNoteInStore(item.id, text);
    } catch (e) {
      console.error("Update note failed:", e);
    }
    setEditingNote(false);
  };

  const handleNoteKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleNoteSave();
    }
    if (e.key === "Escape") {
      setEditingNote(false);
    }
  };

  const preview = item.plain_text
    ? item.plain_text.slice(0, 200) +
      (item.plain_text.length > 200 ? "..." : "")
    : "";

  const time = new Date(item.created_at).toLocaleString("zh-CN");

  return (
    <div
      className={`${styles.card} ${item.is_pinned ? styles.pinned : ""} ${item.keep_forever ? styles.keepForever : ""}`}
      onClick={handleCardClick}
    >
      <div className={styles.body}>
        {item.content_type === 2 && item.thumb_path ? (
          <img className={styles.thumb} src={convertFileSrc(item.thumb_path!)} alt="" />
        ) : (
          <p className={styles.preview}>{preview || "(无内容)"}</p>
        )}
      </div>

      {editingNote ? (
        <div className={styles.noteEdit} onClick={(e) => e.stopPropagation()}>
          <input
            className={styles.noteInput}
            value={noteDraft}
            onChange={(e) => setNoteDraft(e.target.value)}
            onBlur={handleNoteSave}
            onKeyDown={handleNoteKeyDown}
            placeholder="输入备注..."
            autoFocus
          />
        </div>
      ) : item.note ? (
        <div className={styles.noteDisplay} onClick={handleNoteClick}>
          {item.note}
        </div>
      ) : null}

      <div className={styles.footer}>
        <div className={styles.meta}>
          <span className={styles.time}>{time}</span>
          <span className={styles.tag}>
            {TYPE_LABELS[item.content_type] ?? "未知"}
          </span>
        </div>
        <div className={styles.actions}>
          <button
            className={`${styles.btn} ${item.keep_forever ? styles.kfActive : ""}`}
            onClick={handleKeepForever}
            title={item.keep_forever ? "取消永久保留" : "永久保留"}
          >
            {item.keep_forever ? "\u{1F512}" : "\u{1F513}"}
          </button>
          <button
            className={styles.btn}
            onClick={handleNoteClick}
            title="编辑备注"
          >
            &#x1F58A;
          </button>
          <button
            className={`${styles.btn} ${item.is_pinned ? styles.pinActive : ""}`}
            onClick={handlePin}
            title={item.is_pinned ? "取消置顶" : "置顶"}
          >
            &#x1F4CC;
          </button>
          <button className={styles.btn} onClick={handleDelete} title="删除">
            &#x1F5D1;
          </button>
        </div>
      </div>
    </div>
  );
}
