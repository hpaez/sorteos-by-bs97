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

/** Mirrors `sorteo_core::settings::Theme`; `null` follows Windows. */
export type Theme = "dark" | "light";

/** Mirrors `commands::AppInfo`. */
export interface AppInfo {
  version: string;
  /** The language in use: the streamer's choice, or Windows' language. */
  language: Language;
  /** Whether the streamer chose it (`false` means it follows Windows). */
  languageChosen: boolean;
  /** The streamer's colour choice; `null` follows Windows' light or dark mode. */
  theme: Theme | null;
  /** The channel whose chat is read; empty on first run. */
  channel: string;
  /** Problems met while loading the saved files, already translated. */
  loadErrors: string[];
}

export const appInfo = (): Promise<AppInfo> => invoke<AppInfo>("app_info");

/** Saves the choice; `null` goes back to following Windows. Resolves to the language in use. */
export const setLanguage = (language: Language | null): Promise<Language> =>
  invoke<Language>("set_language", { language });

/** Saves the colour choice; `null` follows Windows. */
export const setTheme = (theme: Theme | null): Promise<void> => invoke<void>("set_theme", { theme });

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
  Theme: Theme | null;
  /** Streamloots page name; empty = same as the channel. */
  Streamloots: string;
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
  Items: { Prize: string; Display: string; Login?: string }[];
}

/** Past giveaways, newest first. */
export const history = (): Promise<HistoryEntry[]> => invoke<HistoryEntry[]>("history");

/** Mirrors `chat::Status`: how the connection to the channel's chat is doing. */
export type ChatStatus =
  | "connecting"
  | "live"
  | "reconnecting"
  | "channelNotFound"
  | "refused"
  | "off";

/** Starts reading the saved channel's chat (again, if it was already reading). */
export const connectChat = (): Promise<void> => invoke<void>("connect_chat");

/** Leaves the real chat and lets made-up viewers chat for a while, to try the app. */
export const startDemo = (): Promise<void> => invoke<void>("start_demo");

export const disconnectChat = (): Promise<void> => invoke<void>("disconnect_chat");

export const onChatStatus = (handler: (status: ChatStatus) => void): Promise<UnlistenFn> =>
  listen<ChatStatus>("chat-status", (event) => handler(event.payload));

/** Someone chatted or was banned: time to reload the participant list. */
export const onParticipantsChanged = (handler: () => void): Promise<UnlistenFn> =>
  listen("participants-changed", () => handler());

/** Mirrors `participants::Row`. */
export interface ParticipantRow {
  login: string;
  display: string;
  /** Chat colour, `#rrggbb` or empty. */
  color: string;
  sub: boolean;
  moderator: boolean;
  vip: boolean;
  owner: boolean;
  manual: boolean;
  /** Why they are left out, already translated; `null` if they take part. */
  leftOut: string | null;
  tickets: number;
  /** Chance of winning a single draw, 0 to 1. */
  chance: number;
}

/** Mirrors `participants::Participants`. */
export interface Participants {
  eligible: number;
  tickets: number;
  seen: number;
  rows: ParticipantRow[];
}

export const participants = (): Promise<Participants> => invoke<Participants>("participants");

/** Adds hand-typed people; rejects with a translated message if they couldn't be saved. */
export const addManual = (names: string): Promise<{ added: number; invalid: string[] }> =>
  invoke("add_manual", { names });

export const removeManual = (login: string): Promise<void> => invoke<void>("remove_manual", { login });

/** Forgets chat activity; hand-added people stay. */
export const clearChat = (): Promise<void> => invoke<void>("clear_chat");

/** Mirrors `round::Phase`. */
export type Phase = "open" | "closed" | "drawing" | "revealed";

/** Mirrors `round::Reply`. */
export type Reply = "hidden" | "waiting" | "responded" | "late" | "noResponse";

/** Mirrors `round::Winner`. */
export interface Winner {
  prize: string;
  login: string;
  display: string;
  color: string;
  chance: number;
  reply: Reply;
  /** Reply status in words, with the countdown; empty while hidden. */
  replyText: string;
  chat: string[];
}

/** Mirrors `round::Card`: one winner and everything they won this round. */
export interface Card {
  login: string;
  display: string;
  color: string;
  count: number;
  namedPrizes: string[];
  chance: number;
  reply: Reply;
  replyText: string;
  chat: string[];
}

/** Mirrors `round::Round`. */
export interface Round {
  phase: Phase;
  /** Names for the drum animation. */
  entrants: string[];
  /** Pending winners while drawing, revealed winners afterwards. */
  winners: Winner[];
  /** Revealed winners grouped by person, most prizes first. */
  cards: Card[];
  /** The "Copy for chat" line; empty until revealed. */
  announcement: string;
  notice: string | null;
}

export const round = (): Promise<Round> => invoke<Round>("round");

/** Round commands; each resolves to the new round or rejects with a translated message. */
export const closeEntries = (): Promise<Round> => invoke<Round>("close_entries");
export const reopenEntries = (): Promise<Round> => invoke<Round>("reopen_entries");
export const draw = (): Promise<Round> => invoke<Round>("draw");
export const reveal = (): Promise<Round> => invoke<Round>("reveal");
export const cancelDraw = (): Promise<Round> => invoke<Round>("cancel_draw");
export const reroll = (login: string): Promise<Round> => invoke<Round>("reroll", { login });
export const newRound = (): Promise<Round> => invoke<Round>("new_round");

/** Mirrors `problems::Problem`: something that went wrong, already translated. */
export interface Problem {
  /** Unix milliseconds. */
  at: number;
  message: string;
}

/** The latest problems of this session, newest first. */
export const recentProblems = (): Promise<Problem[]> => invoke<Problem[]>("recent_problems");

/** Emitted whenever a problem is shown and written to errors.log. */
export const onProblemLogged = (handler: (message: string) => void): Promise<UnlistenFn> =>
  listen<string>("problem-logged", (event) => handler(event.payload));

/** Shows errors.log in Explorer; rejects with a translated message if there is none yet. */
export const showErrorLog = (): Promise<void> => invoke<void>("show_error_log");

/** Mirrors `sorteo_core::chests::ChestPool`: who can win chests. */
export type ChestPool = "everyone" | "subs";

/** Mirrors `chests::ChestRow`: one winner and how many chests they get. */
export interface ChestRow {
  login: string;
  display: string;
  color: string;
  chests: number;
  /** Ticked off as gifted on Streamloots. */
  given: boolean;
}

/** Mirrors `chests::ChestRound`: the last chest draw. */
export interface ChestRound {
  pool: ChestPool;
  total: number;
  given: number;
  winners: ChestRow[];
  pageUrl: string;
  /** Chat lines that name the winners and say where to get the chests. */
  message: string[];
}

/** Draws chests; rejects with a translated message when nobody can win. */
export const drawChests = (count: number, pool: ChestPool): Promise<ChestRound> =>
  invoke<ChestRound>("draw_chests", { count, pool });

/** The last chest draw, or null before the first one. */
export const chestRound = (): Promise<ChestRound | null> => invoke<ChestRound | null>("chest_round");

export const markChestsGiven = (login: string, given: boolean): Promise<ChestRound | null> =>
  invoke<ChestRound | null>("mark_chests_given", { login, given });

export const clearChests = (): Promise<void> => invoke<void>("clear_chests");

/** The Streamloots page name in use (the channel's unless another was saved). */
export const streamlootsPage = (): Promise<string> => invoke<string>("streamloots_page");

/** Saves a page name or address; empty goes back to the channel's. Resolves to the page in use. */
export const setStreamlootsPage = (page: string): Promise<string> =>
  invoke<string>("set_streamloots_page", { page });

/** Opens the streamer's Streamloots page in the browser (the only Streamloots address allowed). */
export const openStreamloots = (url: string): Promise<void> => openUrl(url);

/** Mirrors `updates::NewVersion`. */
export interface NewVersion {
  version: string;
  /** What changed, one change per line. */
  notes: string;
}

/** The newer version to offer, or null (also when GitHub can't be reached). */
export const checkUpdate = (): Promise<NewVersion | null> =>
  invoke<NewVersion | null>("check_update");

/** Installs it and restarts the app; rejects with a translated message, such as while a giveaway runs. */
export const installUpdate = (): Promise<void> => invoke<void>("install_update");
