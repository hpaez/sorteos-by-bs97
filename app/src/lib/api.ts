/**
 * The window's only door to the Rust side: typed wrappers around Tauri commands and events.
 * Components never call `invoke` directly, so the contract with `src-tauri/src/commands.rs`
 * lives in one place.
 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";

/** Mirrors `sorteo_core::settings::Language` (serialized in lowercase). */
export type Language = "en" | "es";

/** Mirrors `commands::AppInfo`. */
export interface AppInfo {
  version: string;
  /** The language in use: the streamer's choice, or Windows' language. */
  language: Language;
  /** Whether the streamer chose it (`false` means it follows Windows). */
  languageChosen: boolean;
  /** The channel whose chat is read; empty on first run. */
  channel: string;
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

/** Saves the channel (typed as `@Name`, `name` or its address); resolves to it normalized. */
export const setChannel = (channel: string): Promise<string> =>
  invoke<string>("set_channel", { channel });

/** Mirrors `sign_in::SignInCode`. */
export interface SignInCode {
  userCode: string;
  verificationUri: string;
  expiresIn: number;
}

export const signedInUser = (): Promise<string | null> => invoke<string | null>("signed_in_user");

/** Asks Twitch for a code; rejects with a translated message. */
export const signInStart = (): Promise<SignInCode> => invoke<SignInCode>("sign_in_start");

/** Waits for the streamer's approval; resolves to their login. */
export const signInFinish = (): Promise<string> => invoke<string>("sign_in_finish");

export const signOut = (): Promise<void> => invoke<void>("sign_out");

/** Opens Twitch's activation page in the default browser (the only address allowed). */
export const openActivation = (uri: string): Promise<void> => openUrl(uri);
