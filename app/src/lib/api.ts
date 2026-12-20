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

/** Who can enter: 0 = active in chat, 1 = keyword (numbers as saved by version 2.1). */
export type EntryMode = 0 | 1;
/** How prizes are handed out: 0 Single, 1 Normal, 2 Even, 3 Chaotic, 4 Biased. */
export type DistMode = 0 | 1 | 2 | 3 | 4;

/** Mirrors `sorteo_core::settings::Settings` as saved in settings.json. */
export interface Settings {
  Channel: string;
  Entry: EntryMode;
  /** Minutes of activity that count; 0 = the whole stream. */
  WindowMin: number;
  Keyword: string;
  KeywordAnywhere: boolean;
  Prizes: number;
  /** One per line. */
  PrizeNames: string;
  Dist: DistMode;
  Luck: number;
  SubsOnly: boolean;
  NoMods: boolean;
  NoOwner: boolean;
  ExcludePrev: boolean;
  IncludeViewers: boolean;
  /** Seconds a winner has to reply; 0 = no limit. */
  RespondSec: number;
  Announce: boolean;
  Language: Language | null;
}

export const giveawaySettings = (): Promise<Settings> => invoke<Settings>("giveaway_settings");

/** Saves; resolves to the settings as saved (out-of-range values fixed). */
export const saveGiveawaySettings = (settings: Settings): Promise<Settings> =>
  invoke<Settings>("save_giveaway_settings", { settings });

export const blacklist = (): Promise<string[]> => invoke<string[]>("blacklist");

/** Blocks the typed names; resolves to the ones that aren't valid Twitch logins. */
export const block = (names: string): Promise<string[]> => invoke<string[]>("block", { names });

export const unblock = (names: string[]): Promise<void> => invoke<void>("unblock", { names });

/** Adds back the well-known chat bots. */
export const restoreBots = (): Promise<void> => invoke<void>("restore_bots");

/** Mirrors `sorteo_core::models::HistoryEntry` as saved in history.json. */
export interface HistoryEntry {
  /** Unix milliseconds. */
  At: number;
  Channel: string;
  Items: { Prize: string; Display: string }[];
}

/** Past giveaways, newest first. */
export const history = (): Promise<HistoryEntry[]> => invoke<HistoryEntry[]>("history");
