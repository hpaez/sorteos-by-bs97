/**
 * The window's only door to the Rust side: typed wrappers around Tauri commands and events.
 * Components never call `invoke` directly, so the contract with `src-tauri/src/commands.rs`
 * lives in one place.
 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Mirrors `sorteo_core::settings::Language` (serialized in lowercase). */
export type Language = "en" | "es";

/** Mirrors `commands::AppInfo`. */
export interface AppInfo {
  version: string;
  /** The language in use: the streamer's choice, or Windows' language. */
  language: Language;
  /** Whether the streamer chose it (`false` means it follows Windows). */
  languageChosen: boolean;
  /** Problems met while loading the saved files, already translated. */
  loadErrors: string[];
}

export const appInfo = (): Promise<AppInfo> => invoke<AppInfo>("app_info");

/** Saves the choice; `null` goes back to following Windows. Resolves to the language in use. */
export const setLanguage = (language: Language | null): Promise<Language> =>
  invoke<Language>("set_language", { language });

/** Emitted by the Rust side whenever the language in use changes. */
export const onLanguageChanged = (handler: (language: Language) => void): Promise<UnlistenFn> =>
  listen<Language>("language-changed", (event) => handler(event.payload));
