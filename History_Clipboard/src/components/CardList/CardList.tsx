import { useRef } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useStore } from "../../store/useStore";
import ClipCard from "../ClipCard/ClipCard";
import styles from "./CardList.module.css";

export default function CardList() {
  const items = useStore((s) => s.items);
  const searchQuery = useStore((s) => s.searchQuery);
  const parentRef = useRef<HTMLDivElement>(null);

  // Sort: pinned first, then by created_at desc
  const sorted = [...items].sort((a, b) => {
    if (a.is_pinned !== b.is_pinned) return a.is_pinned ? -1 : 1;
    return new Date(b.created_at).getTime() - new Date(a.created_at).getTime();
  });

  const virtualizer = useVirtualizer({
    count: sorted.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 80,
    gap: 8,
  });

  if (sorted.length === 0) {
    return (
      <div className={styles.empty}>
        {searchQuery ? "没有找到匹配的内容" : "暂无剪贴板记录"}
      </div>
    );
  }

  return (
    <div ref={parentRef} className={styles.list}>
      <div
        style={{
          height: `${virtualizer.getTotalSize()}px`,
          width: "100%",
          position: "relative",
        }}
      >
        {virtualizer.getVirtualItems().map((virtualRow) => (
          <div
            key={sorted[virtualRow.index].id}
            style={{
              position: "absolute",
              top: 0,
              left: 0,
              width: "100%",
              height: `${virtualRow.size}px`,
              transform: `translateY(${virtualRow.start}px)`,
            }}
          >
            <ClipCard item={sorted[virtualRow.index]} />
          </div>
        ))}
      </div>
    </div>
  );
}
