import en from "./en.json";
import es from "./es.json";

export type Key = keyof typeof en;

const dictionaries: Record<string, Record<Key, string>> = { en, es };

export const locale = $state({ current: navigator.language.toLowerCase().startsWith("es") ? "es" : "en" });

document.documentElement.lang = locale.current;

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const dictionary = dictionaries[locale.current] ?? en;
  return Object.entries(values).reduce(
    (text, [name, value]) => text.replace(`{${name}}`, String(value)),
    dictionary[key] ?? en[key],
  );
}
