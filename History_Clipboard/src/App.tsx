import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  register,
  unregister,
} from "@tauri-apps/plugin-global-shortcut";
import SearchBar from "./components/SearchBar/SearchBar";
import CardList from "./components/CardList/CardList";
import SettingsBar from "./components/SettingsBar/SettingsBar";
import ConfirmDialog from "./components/ConfirmDialog/ConfirmDialog";
import CloseConfirm from "./components/CloseConfirm/CloseConfirm";
import Toast from "./components/Toast/Toast";
import { useStore } from "./store/useStore";
import type { ClipItem, AppSettings } from "./types";
import styles from "./App.module.css";

function App() {
  const confirmTarget = useStore((s) => s.confirmTarget);
  const toast = useStore((s) => s.toast);
  const closeDialogOpen = useStore((s) => s.closeDialogOpen);
  const setItems = useStore((s) => s.setItems);
  const searchQuery = useStore((s) => s.searchQuery);
  const setSettings = useStore((s) => s.setSettings);
  const setCloseDialogOpen = useStore((s) => s.setCloseDialogOpen);

  const fetchItems = async () => {
    try {
      const items = await invoke<ClipItem[]>("get_items", {
        search: searchQuery || null,
      });
      setItems(items);
    } catch (e) {
      console.error("Failed to fetch items:", e);
    }
  };

  useEffect(() => {
    fetchItems();
  }, [searchQuery]);

  useEffect(() => {
    const unlisten = listen("clipboard-updated", () => {
      fetchItems();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [searchQuery]);

  useEffect(() => {
    invoke<AppSettings>("get_settings")
      .then((s) => setSettings(s))
      .catch((e) => console.error("Failed to load settings:", e));
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    getCurrentWindow()
      .onCloseRequested((event) => {
        event.preventDefault();
        setCloseDialogOpen(true);
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  useEffect(() => {
    register("Ctrl+Shift+V", async (event) => {
      if (event.state === "Pressed") {
        const win = getCurrentWindow();
        if (await win.isVisible()) {
          await win.hide();
        } else {
          await win.show();
          await win.setFocus();
        }
      }
    }).catch((e) => console.error("Failed to register shortcut:", e));

    return () => {
      unregister("Ctrl+Shift+V").catch(() => {});
    };
  }, []);

  return (
    <div className={styles.app}>
      <SearchBar />
      <CardList />
      <SettingsBar />
      {confirmTarget !== null && <ConfirmDialog />}
      {closeDialogOpen && <CloseConfirm />}
      {toast && <Toast />}
    </div>
  );
}

export default App;
