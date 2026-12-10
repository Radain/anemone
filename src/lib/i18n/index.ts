import { en, type TranslationKey } from './en';
import { es } from './es';
export type { TranslationKey };

export interface LocaleOption {
  code: string;
  label: string;
}

export const AVAILABLE_LOCALES: LocaleOption[] = [
  { code: 'es', label: 'Español' },
  { code: 'en', label: 'English' },
];

const dictionaries: Record<string, Record<TranslationKey, string>> = {
  en,
  es,
};

export function translate(locale: string, key: TranslationKey): string {
  const dict = dictionaries[locale] ?? dictionaries.en;
  return dict[key] ?? dictionaries.en[key] ?? key;
}
