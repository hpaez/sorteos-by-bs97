/** Bindings the Worker runs with. */
export interface Env {
  /** Public Client ID of the Twitch app. */
  TWITCH_CLIENT_ID: string;
  /** Secret of the Twitch app; set with `wrangler secret put TWITCH_CLIENT_SECRET`. */
  TWITCH_CLIENT_SECRET: string;
  /** Twitch user id of the Sorteos_by_BS97 bot account. */
  BOT_USER_ID: string;
  /** One `AnnouncementLimit` per channel. */
  ANNOUNCEMENT_LIMIT: DurableObjectNamespace;
}

/** `fetch`, injectable so tests never reach Twitch. */
export type Fetch = (input: string, init?: RequestInit) => Promise<Response>;
