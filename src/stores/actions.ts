import { create } from "zustand";
import type { ActionRecord, ConfirmRequest } from "../types";

interface ActionsStore {
  history: ActionRecord[];
  pendingConfirm: ConfirmRequest | null;
  addAction: (record: ActionRecord) => void;
  setHistory: (history: ActionRecord[]) => void;
  setPendingConfirm: (request: ConfirmRequest | null) => void;
  clear: () => void;
}

export const useActionsStore = create<ActionsStore>((set) => ({
  history: [],
  pendingConfirm: null,
  addAction: (record) => set((state) => ({ history: [...state.history, record] })),
  setHistory: (history) => set({ history }),
  setPendingConfirm: (request) => set({ pendingConfirm: request }),
  clear: () => set({ history: [], pendingConfirm: null }),
}));
