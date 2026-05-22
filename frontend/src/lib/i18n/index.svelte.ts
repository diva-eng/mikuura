import en from './en';
import zh from './zh';
import ja from './ja';

/** Master list of supported locales — add new entries here to enable more languages. */
export const LOCALES = [
	{ code: 'en' as const, label: 'EN', native: 'English' },
	{ code: 'zh' as const, label: 'ZH', native: '中文' },
	{ code: 'ja' as const, label: 'JA', native: '日本語' },
	// { code: 'ko' as const, label: 'KO', native: '한국어' },
] as const satisfies ReadonlyArray<{ code: string; label: string; native: string }>;

export type Locale = (typeof LOCALES)[number]['code'];

const DICTS: Record<Locale, Record<string, string>> = {
	en: en as Record<string, string>,
	zh: zh as Record<string, string>,
	ja: ja as Record<string, string>,
};

const HTML_LANG: Record<Locale, string> = {
	en: 'en',
	zh: 'zh-CN',
	ja: 'ja',
};

// Private module-level state (not exported directly because $state cannot be
// both exported and reassigned in the same module — Svelte 5 constraint).
let _locale = $state<Locale>('en');

/** Read the current locale reactively. */
export function getLocale(): Locale {
	return _locale;
}

/**
 * Translate a key, optionally interpolating {param} placeholders.
 * Falls back to English, then to the raw key.
 */
export function t(key: string, params?: Record<string, string | number>): string {
	const dict = DICTS[_locale] ?? DICTS.en;
	let str = dict[key] ?? (DICTS.en)[key] ?? key;
	if (params) {
		for (const [k, v] of Object.entries(params)) {
			str = str.replaceAll(`{${k}}`, String(v));
		}
	}
	return str;
}

export function setLocale(l: Locale) {
	_locale = l;
	try {
		localStorage.setItem('miku-locale', l);
	} catch (_) {}
	if (typeof document !== 'undefined') {
		document.documentElement.lang = HTML_LANG[l] ?? 'en';
	}
}

/** Call once on app mount to restore persisted locale. */
export function initLocale() {
	try {
		const saved = localStorage.getItem('miku-locale') as Locale | null;
		if (saved && saved in DICTS) setLocale(saved);
	} catch (_) {}
}
