import { useCallback, useEffect, useRef } from "react";
import { useStore } from "../../store/useStore";
import styles from "./SearchBar.module.css";

export default function SearchBar() {
  const query = useStore((s) => s.searchQuery);
  const setSearchQuery = useStore((s) => s.setSearchQuery);
  const inputRef = useRef<HTMLInputElement>(null);
  const debounceRef = useRef<ReturnType<typeof setTimeout>>();

  const handleChange = useCallback(
    (value: string) => {
      clearTimeout(debounceRef.current);
      debounceRef.current = setTimeout(() => {
        setSearchQuery(value);
      }, 200);
    },
    [setSearchQuery],
  );

  const handleClear = useCallback(() => {
    setSearchQuery("");
    if (inputRef.current) {
      inputRef.current.value = "";
      inputRef.current.focus();
    }
  }, [setSearchQuery]);

  useEffect(() => {
    return () => clearTimeout(debounceRef.current);
  }, []);

  return (
    <div className={styles.container}>
      <span className={styles.icon}>&#x1F50D;</span>
      <input
        ref={inputRef}
        className={styles.input}
        type="text"
        placeholder="搜索剪贴板历史..."
        defaultValue={query}
        onChange={(e) => handleChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") handleClear();
        }}
      />
      {query && (
        <button
          className={styles.clear}
          onClick={handleClear}
          aria-label="清除搜索"
        >
          &times;
        </button>
      )}
    </div>
  );
}
