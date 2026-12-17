import { create } from "zustand";
import type { ChatMessage, SessionState } from "../types";

interface SessionStore {
  state: SessionState;
  sessionId: string | null;
  sidecar: string;
  messages: ChatMessage[];
  setState: (state: SessionState, sessionId?: string | null) => void;
  setSidecar: (sidecar: string) => void;
  addMessage: (role: ChatMessage["role"], text: string) => void;
  clear: () => void;
}

export const useSessionStore = create<SessionStore>((set) => ({
  state: "idle",
  sessionId: null,
  sidecar: "unknown",
  messages: [],
  setState: (state, sessionId) =>
    set((prev) => ({
      state,
      sessionId: sessionId === undefined ? prev.sessionId : sessionId,
    })),
  setSidecar: (sidecar) => set({ sidecar }),
  addMessage: (role, text) =>
    set((prev) => ({
      messages: [
        ...prev.messages,
        { id: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`, role, text },
      ],
    })),
  clear: () => set({ state: "idle", sessionId: null, messages: [] }),
}));
