import type { ItemType, Location } from './api';

// Global app state using Svelte 5 runes
export const appState = $state({
	user: null as {
		user_id: string;
		username: string;
		role: string;
		warn_default_password: boolean;
	} | null,
	statusMsg: '',
	statusKind: 'info' as 'info' | 'error' | 'ok',
	itemTypes: [] as ItemType[],
	locations: [] as Location[],
});

export function setStatus(msg: string, kind: 'info' | 'error' | 'ok' = 'info') {
	appState.statusMsg = msg;
	appState.statusKind = kind;
}

export function clearStatus() {
	appState.statusMsg = '';
	appState.statusKind = 'info';
}
