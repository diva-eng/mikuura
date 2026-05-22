<script lang="ts">
	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';
	import { appState } from '../stores.svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { auth } from '../api';
	import { dispatch, registerKeys, PRI_NAV, PRI_GLOBAL, PRI_PAGE } from '$lib/keyboard';
	import { t, initLocale } from '$lib/i18n';
	import LangSelect from './LangSelect.svelte';

	interface FKey {
		n: number;
		label: string;
		action?: () => void;
		disabled?: boolean;
	}
	interface Hint {
		key: string;
		label: string;
	}

	let {
		fkeys = [],
		hints = [],
		children,
	}: { fkeys?: FKey[]; hints?: Hint[]; children?: Snippet } = $props();

	const THEMES = ['blue', 'phosphor', 'amber'] as const;
	type Theme = (typeof THEMES)[number];
	let theme = $state<Theme>('blue');

	// ── Nav tabs — re-derived when locale changes so labels update instantly ──
	const NAV = $derived(
		appState.user?.role === 'admin'
			? [
					{ fn: 1, label: t('nav.items'), href: '/items' },
					{ fn: 2, label: t('nav.types'), href: '/types' },
					{ fn: 3, label: t('nav.locations'), href: '/locations' },
					{ fn: 5, label: t('nav.stats'), href: '/stats' },
					{ fn: 7, label: t('nav.admin'), href: '/admin' },
					{ fn: 8, label: t('nav.backup'), href: '/backup' },
					{ fn: 9, label: t('nav.keys'), href: '/keys' },
				]
			: [
					{ fn: 1, label: t('nav.items'), href: '/items' },
					{ fn: 2, label: t('nav.types'), href: '/types' },
					{ fn: 3, label: t('nav.locations'), href: '/locations' },
					{ fn: 5, label: t('nav.stats'), href: '/stats' },
					{ fn: 8, label: t('nav.backup'), href: '/backup' },
					{ fn: 9, label: t('nav.keys'), href: '/keys' },
				]
	);

	const currentPath = $derived(page.url.pathname);

	function isActive(href: string) {
		if (href === '/items') return currentPath === '/' || currentPath.startsWith('/items');
		return currentPath.startsWith(href);
	}

	function cycleTheme() {
		const idx = THEMES.indexOf(theme);
		theme = THEMES[(idx + 1) % THEMES.length];
		document.documentElement.setAttribute('data-theme', theme);
		try {
			localStorage.setItem('miku-theme', theme);
		} catch (_) {}
	}

	// ── fkeys prop → keyboard registration (re-registers whenever prop changes) ──
	let _fkeyCleanup: (() => void) | undefined;
	$effect(() => {
		_fkeyCleanup?.();
		const snapshot = fkeys; // reactive dependency
		_fkeyCleanup = registerKeys((e) => {
			const fkey = snapshot.find((k) => !k.disabled && e.key === `F${k.n}`);
			if (fkey) {
				fkey.action?.();
				return true;
			}
			return false;
		}, PRI_PAGE);
	});

	// ── Clock ─────────────────────────────────────────────────
	let clockStr = $state('--:--:--');

	// ── Leek spinner ──────────────────────────────────────────
	// Each frame rotates the "handle" 45° — creates a spinning effect
	const SPIN = ['─', '╲', '│', '╱'] as const;
	let leekFrame = $state(0);

	// Build leek banner: 12 leeks, each offset by index so they ripple like a wave
	const leekBanner = $derived(
		Array.from({ length: 12 }, (_, i) => {
			const a = SPIN[(leekFrame + i) % 4];
			const b = SPIN[(leekFrame + i + 2) % 4];
			return ` ・ ${a}(葱)${b}`;
		}).join('') + ' ・'
	);

	onMount(() => {
		try {
			const saved = (localStorage.getItem('miku-theme') as Theme) || 'blue';
			theme = THEMES.includes(saved) ? saved : 'blue';
			document.documentElement.setAttribute('data-theme', theme);
		} catch (_) {}
		initLocale();

		function tick() {
			const d = new Date();
			const h = String(d.getHours()).padStart(2, '0');
			const m = String(d.getMinutes()).padStart(2, '0');
			const s = String(d.getSeconds()).padStart(2, '0');
			const sep = d.getSeconds() % 2 === 0 ? ':' : ' ';
			clockStr = `${h}${sep}${m}${sep}${s}`;
		}
		tick();
		const clockId = setInterval(tick, 1000);
		const leekId = setInterval(() => {
			leekFrame = (leekFrame + 1) % 4;
		}, 120);

		// F10 logout — overridable by pages via PRI_PAGE
		const unregLogout = registerKeys((e) => {
			if (e.key === 'F10') {
				auth.logout().then(() => goto('/login'));
				return true;
			}
			return false;
		}, PRI_GLOBAL);

		// Tab navigation — lowest priority, only fires when no page handler claims the key
		const unregNav = registerKeys((e) => {
			const nav = NAV.find((n) => e.key === `F${n.fn}`);
			if (nav) {
				goto(nav.href);
				return true;
			}
			return false;
		}, PRI_NAV);

		return () => {
			clearInterval(clockId);
			clearInterval(leekId);
			unregLogout();
			unregNav();
			_fkeyCleanup?.();
		};
	});

	const themeLabel: Record<Theme, string> = { blue: 'BLUE', phosphor: 'PHOS', amber: 'AMBR' };
</script>

<svelte:window onkeydown={dispatch} />

<div id="app">
	<!-- ── Title bar ── -->
	<div class="titlebar">
		<span class="titlebar__left">
			{#if appState.user}■ {appState.user.username.toUpperCase()}{/if}
		</span>
		<span class="titlebar__title">{t('shell.title')}</span>
		<span class="titlebar__right">
			<span
				style="font-size:13px; opacity:0.7; margin-right:4px; font-family:var(--font); display:inline-block; min-width:8ch; white-space:nowrap; text-align:right; letter-spacing:1px"
				>{clockStr}</span
			>
			<button class="theme-btn" onclick={cycleTheme}>{themeLabel[theme]}</button>
			<LangSelect />
			<button class="winbtn" tabindex="-1">_</button>
			<button class="winbtn" tabindex="-1">□</button>
			<button class="winbtn" tabindex="-1">✕</button>
		</span>
	</div>

	<!-- ── Nav / menu tab bar ── -->
	<div class="menubar">
		{#each NAV as tab}
			<a
				class="menutab {isActive(tab.href) ? 'active' : ''}"
				href={tab.href}
				onclick={(e) => {
					e.preventDefault();
					goto(tab.href);
				}}
			>
				<span class="fn">F{tab.fn}</span>{tab.label}
			</a>
		{/each}
		<div style="flex:1"></div>
		<div
			style="display:flex; align-items:center; padding:0 8px; font-size:12px; opacity:0.5; gap:6px"
		>
			<span class="blink">■</span> {t('shell.online')}
		</div>
	</div>

	<!-- ── Info bar — date/version only (status is in statusbar below) ── -->
	<div class="infobar">
		<span style="opacity:0.6">{t('shell.ready')} <span class="blink">█</span></span>
		<span style="opacity:0.4; font-size:12px; letter-spacing:1px"
			>{new Date().toLocaleDateString('sv')}</span
		>
	</div>

	<!-- ── Main content ── -->
	<div class="main">
		{@render children?.()}
	</div>

	<!-- ── F-key action bar ── -->
	<div class="fkeybar">
		{#each fkeys as k}
			<button
				class="fkey {k.disabled ? 'fkey--disabled' : ''}"
				onclick={() => {
					if (!k.disabled && k.action) k.action();
				}}
				tabindex="-1"
			>
				<span class="fkey__num">F{k.n}</span>
				<span class="fkey__label">{k.label.toUpperCase()}</span>
			</button>
		{/each}
		<div style="flex:1; background:var(--bg2)"></div>
		{#if hints.length}
			<div class="fkeybar__hints">
				{#each hints as h, i}
					{#if i > 0}<span class="fkeybar__hint-sep">│</span>{/if}
					<span class="fkeybar__hint-key">{h.key}</span>
					<span>{h.label}</span>
				{/each}
			</div>
		{/if}
		<button
			class="fkey"
			style="flex:0 0 auto"
			onclick={() => auth.logout().then(() => goto('/login'))}
			tabindex="-1"
		>
			<span class="fkey__num">F10</span>
			<span class="fkey__label">{t('nav.logout')}</span>
		</button>
	</div>

	<!-- ── Status / leek ticker ── -->
	<div class="statusbar">
		<span class="statusbar__left statusbar__left--{appState.statusKind ?? ''}">
			{#if appState.statusMsg}
				{#if appState.statusKind === 'ok'}✓
				{:else if appState.statusKind === 'error'}✗
				{/if}{appState.statusMsg.toUpperCase()}
			{:else}
				{t('shell.ready')}
			{/if}
		</span>
		<div class="statusbar__track">
			<span class="statusbar__leek">{leekBanner}</span>
		</div>
		<span class="statusbar__right">{t('shell.version')}</span>
	</div>
</div>
