import en from "./en.json";
import es from "./es.json";

export type Key = keyof typeof en;
export type Language = "auto" | "en" | "es";

const LANGUAGE_KEY = "noxglow.language";

const dictionaries: Record<string, Record<Key, string>> = { en, es };

function storedChoice(): Language {
  try {
    const value = localStorage.getItem(LANGUAGE_KEY);
    return value === "en" || value === "es" ? value : "auto";
  } catch {
    return "auto";
  }
}

function resolve(choice: Language): "en" | "es" {
  if (choice !== "auto") return choice;
  return navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
}

const initial = storedChoice();

export const locale = $state<{ choice: Language; current: "en" | "es" }>({
  choice: initial,
  current: resolve(initial),
});

function apply(choice: Language): void {
  locale.choice = choice;
  locale.current = resolve(choice);
  document.documentElement.lang = locale.current;
}

apply(initial);

addEventListener("storage", (event) => {
  if (event.key === LANGUAGE_KEY) apply(storedChoice());
});

export function chooseLanguage(choice: Language): void {
  try {
    if (choice === "auto") localStorage.removeItem(LANGUAGE_KEY);
    else localStorage.setItem(LANGUAGE_KEY, choice);
  } finally {
    apply(choice);
  }
}

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const dictionary = dictionaries[locale.current] ?? en;
  return Object.entries(values).reduce(
    (text, [name, value]) => text.replace(`{${name}}`, String(value)),
    dictionary[key] ?? en[key],
  );
}
