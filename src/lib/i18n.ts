import { derived, writable, get } from "svelte/store";
import translations from "./zh-CN.json";
import { isWeb } from "./runtime";

export type Language = "auto" | "zh-CN" | "en";
const key = "tunnelflow.language";
function preference(value: string | null): Language {
  return value === "zh-CN" || value === "en" ? value : "auto";
}
function readLanguage(): Language {
  try {
    return preference(localStorage.getItem(key));
  } catch {
    return "auto";
  }
}
export const language = writable<Language>(readLanguage());
export function setLanguage(value: string) {
  const next = preference(value);
  language.set(next);
  try {
    localStorage.setItem(key, next);
  } catch {
    /* 受限浏览器中仅在当前页面生效。 */
  }
}
const system = writable(
  typeof navigator === "undefined" ? "en" : navigator.language,
);
export const locale = derived([language, system], ([$language, $system]) =>
  $language === "auto"
    ? /^zh(-|$)/i.test($system)
      ? "zh-CN"
      : "en"
    : $language,
);
const zh: Record<string, string> = translations;
export const tr = derived(
  locale,
  (current) =>
    (message: string, ...values: unknown[]) => {
      const text =
        current === "zh-CN" && Object.prototype.hasOwnProperty.call(zh, message)
          ? zh[message]
          : message;
      return text.replace(/\{(\d+)\}/g, (match, i) =>
        i < values.length ? String(values[i]) : match,
      );
    },
);
export function initI18n() {
  const refresh = () => system.set(navigator.language);
  const sync = (event: StorageEvent) => {
    if (event.key === key || event.key === null) language.set(readLanguage());
  };
  window.addEventListener("languagechange", refresh);
  window.addEventListener("storage", sync);
  const unsubscribe = locale.subscribe((value) => {
    document.documentElement.lang = value;
    if (!isWeb)
      void import("@tauri-apps/api/event").then(({ emit }) =>
        emit("ui://language", value),
      );
  });
  return () => {
    unsubscribe();
    window.removeEventListener("languagechange", refresh);
    window.removeEventListener("storage", sync);
  };
}

export const translate = (key: string, ...args: unknown[]) =>
  get(tr)(key, ...args);
