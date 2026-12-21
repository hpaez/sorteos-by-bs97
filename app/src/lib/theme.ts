/**
 * The window's colours. The choice is saved by the Rust side; this module applies it as
 * `data-theme` on <html>, where app.css picks the palette. "Follow Windows" tracks the
 * system's light or dark mode live, also when it changes while the app is open.
 */
import { writable } from "svelte/store";

import type { Theme } from "./api";

/** The streamer's choice; `null` follows Windows. */
export const themeChoice = writable<Theme | null>(null);

const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

/** The palette a choice means right now. */
export const resolve = (choice: Theme | null, prefersDark: boolean): Theme =>
  choice ?? (prefersDark ? "dark" : "light");

function apply(choice: Theme | null): void {
  document.documentElement.dataset.theme = resolve(choice, systemDark.matches);
}

let current: Theme | null = null;
themeChoice.subscribe((choice) => {
  current = choice;
  apply(choice);
});
systemDark.addEventListener("change", () => apply(current));
