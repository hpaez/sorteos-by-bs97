/**
 * The window's text, from the same Fluent files as the Rust side (`locales/{en,es}/app.ftl`).
 * `t` is a Svelte store, so every label re-renders when the language changes.
 */
import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import { derived, writable } from "svelte/store";

import en from "../../../locales/en/app.ftl?raw";
import es from "../../../locales/es/app.ftl?raw";
import type { Language } from "./api";

const sources: Record<Language, string> = { en, es };

function bundle(language: Language): FluentBundle {
  // Same choice as the Rust translator: no Unicode isolation marks around arguments.
  const b = new FluentBundle(language, { useIsolating: false });
  const errors = b.addResource(new FluentResource(sources[language]));
  if (errors.length > 0) {
    console.error(`locales/${language}/app.ftl`, errors);
  }
  return b;
}

const bundles: Record<Language, FluentBundle> = { en: bundle("en"), es: bundle("es") };

export const language = writable<Language>("en");

/** `$t("ui-title")`, or `$t("id", { name: "Ana" })`. A missing id shows as itself. */
export const t = derived(language, (lang) => {
  const b = bundles[lang];
  return (id: string, args?: Record<string, FluentVariable>): string => {
    const pattern = b.getMessage(id)?.value;
    return pattern ? b.formatPattern(pattern, args ?? null) : id;
  };
});
