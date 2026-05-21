/**
 * Universal keyboard priority dispatcher.
 *
 * Handlers registered at higher priority numbers run first.
 * A handler that returns `true` consumes the event — lower-priority
 * handlers and the browser default are skipped.
 *
 * Priority tiers:
 *   PRI_DIALOG  100  — modal / confirm overlays
 *   PRI_PAGE     10  — current page bindings (arrows, letters, F-keys)
 *   PRI_GLOBAL    5  — app-wide keys that pages can override (F10 logout)
 *   PRI_NAV       0  — Shell tab-navigation F-keys (lowest; yields to page)
 */

export const PRI_DIALOG = 100;
export const PRI_PAGE = 10;
export const PRI_GLOBAL = 5;
export const PRI_NAV = 0;

type KeyHandler = (e: KeyboardEvent) => boolean;

interface Entry {
	id: symbol;
	handler: KeyHandler;
	priority: number;
}

const _stack: Entry[] = [];

/** Register a key handler. Returns an unregister function — call it in onDestroy / onMount cleanup. */
export function registerKeys(handler: KeyHandler, priority: number = PRI_PAGE): () => void {
	const id = Symbol();
	_stack.push({ id, handler, priority });
	_stack.sort((a, b) => b.priority - a.priority);
	return () => {
		const i = _stack.findIndex((e) => e.id === id);
		if (i >= 0) _stack.splice(i, 1);
	};
}

/** Single window keydown listener — wire to <svelte:window onkeydown={dispatch}> in Shell. */
export function dispatch(e: KeyboardEvent): void {
	for (const entry of _stack) {
		if (entry.handler(e)) {
			e.preventDefault();
			return;
		}
	}
}

/** True when focus is inside a text input — use to skip navigation shortcuts. */
export function inInput(e: KeyboardEvent): boolean {
	const tag = (e.target as HTMLElement)?.tagName ?? '';
	return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT';
}
