import { create } from "zustand";
import type { ClipItem, AppSettings } from "../types";

interface StoreState {
  // Items
  items: ClipItem[];
  setItems: (items: ClipItem[]) => void;
  removeItem: (id: number) => void;
  togglePinInStore: (id: number) => void;
  updateNoteInStore: (id: number, note: string) => void;
  toggleKeepForeverInStore: (id: number) => void;

  // Search
  searchQuery: string;
  setSearchQuery: (query: string) => void;

  // Settings
  settings: AppSettings;
  setSettings: (settings: AppSettings) => void;

  // Toast
  toast: string | null;
  showToast: (message: string) => void;

  // Confirm dialog
  confirmTarget: number | null;
  setConfirmTarget: (id: number | null) => void;

  // Close dialog
  closeDialogOpen: boolean;
  setCloseDialogOpen: (open: boolean) => void;
}

export const useStore = create<StoreState>((set) => ({
  items: [],
  setItems: (items) => set({ items }),
  removeItem: (id) =>
    set((s) => ({ items: s.items.filter((item) => item.id !== id) })),
  togglePinInStore: (id) =>
    set((s) => ({
      items: s.items.map((item) =>
        item.id === id ? { ...item, is_pinned: !item.is_pinned } : item,
      ),
    })),

  updateNoteInStore: (id, note) =>
    set((s) => ({
      items: s.items.map((item) =>
        item.id === id ? { ...item, note } : item,
      ),
    })),

  toggleKeepForeverInStore: (id) =>
    set((s) => ({
      items: s.items.map((item) =>
        item.id === id
          ? { ...item, keep_forever: !item.keep_forever }
          : item,
      ),
    })),

  searchQuery: "",
  setSearchQuery: (query) => set({ searchQuery: query }),

  settings: { retention_days: 3, max_items: 10000, launch_at_startup: false },
  setSettings: (settings) => set({ settings }),

  toast: null,
  showToast: (message) => {
    set({ toast: message });
    setTimeout(() => set({ toast: null }), 2000);
  },

  confirmTarget: null,
  setConfirmTarget: (id) => set({ confirmTarget: id }),

  closeDialogOpen: false,
  setCloseDialogOpen: (open) => set({ closeDialogOpen: open }),
}));
