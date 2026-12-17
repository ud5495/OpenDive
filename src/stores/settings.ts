import { create } from "zustand";
import { DEFAULT_SETTINGS } from "../lib/settings";
import type { Settings } from "../types";

interface SettingsStore {
  settings: Settings;
  setSettings: (settings: Settings) => void;
  update: <K extends keyof Settings>(key: K, value: Settings[K]) => void;
}

export const useSettingsStore = create<SettingsStore>((set) => ({
  settings: DEFAULT_SETTINGS,
  setSettings: (settings) => set({ settings }),
  update: (key, value) =>
    set((state) => ({
      settings: { ...state.settings, [key]: value },
    })),
}));
