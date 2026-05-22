<script lang="ts">
	import { getLocale, setLocale, LOCALES } from '$lib/i18n';

	let open = $state(false);

	function pick(code: (typeof LOCALES)[number]['code']) {
		setLocale(code);
		open = false;
	}
</script>

<!--
  Click-outside pattern: stopPropagation is called on every button INSIDE
  this component so the window listener only ever fires for true outside clicks.
  No wrapper-div trick needed — buttons are the direct stop points.
-->
<svelte:window onclick={() => { if (open) open = false; }} />

<div class="lang-select">
	<button
		class="theme-btn lang-trigger"
		onclick={(e) => { e.stopPropagation(); open = !open; }}
		aria-haspopup="listbox"
		aria-expanded={open}
		title="Switch language"
	>
		{LOCALES.find((l) => l.code === getLocale())?.label ?? getLocale().toUpperCase()}
		<span class="lang-caret">{open ? '▴' : '▾'}</span>
	</button>

	{#if open}
		<div class="lang-menu" role="listbox">
			{#each LOCALES as loc}
				{@const active = getLocale() === loc.code}
				<button
					class="lang-option"
					class:lang-option--active={active}
					role="option"
					aria-selected={active}
					onclick={(e) => { e.stopPropagation(); pick(loc.code); }}
				>
					<span class="lang-option__mark">{active ? '▶' : ''}</span>
					<span class="lang-option__label">{loc.label}</span>
					<span class="lang-option__native">{loc.native}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.lang-select {
		position: relative;
		display: inline-flex;
		flex-shrink: 0;
	}

	.lang-trigger {
		display: flex;
		align-items: center;
		gap: 3px;
		min-width: 46px;
		justify-content: center;
	}

	.lang-caret {
		/* Force VT323 so this glyph is never hit by Sarasa's 67% size-adjust */
		font-family: 'VT323', monospace;
		font-size: 14px;
		opacity: 0.9;
		line-height: 1;
	}

	/* ── Dropdown panel ── */
	.lang-menu {
		position: absolute;
		top: calc(100% + 3px);
		right: 0;
		z-index: 200;
		background: var(--bg4);
		border: 1px solid var(--border);
		min-width: 120px;
		display: flex;
		flex-direction: column;
		box-shadow: 3px 3px 0 rgba(0, 0, 0, 0.6);
	}

	/* ── Each row ── */
	.lang-option {
		display: grid;
		grid-template-columns: 14px 28px 1fr;
		align-items: center;
		gap: 4px;
		background: transparent;
		color: var(--fg);
		border: none;
		border-bottom: 1px solid var(--border2);
		font-family: var(--font);
		font-size: 12px;
		padding: 5px 8px;
		cursor: pointer;
		text-align: left;
		letter-spacing: 1px;
		width: 100%;
		white-space: nowrap;
	}
	.lang-option:last-child {
		border-bottom: none;
	}
	.lang-option:hover {
		background: var(--select-bg);
		color: var(--select-fg);
	}

	/* Active (current) language */
	.lang-option--active {
		background: var(--bg3);
		color: var(--accent);
	}
	.lang-option--active:hover {
		background: var(--select-bg);
		color: var(--select-fg);
	}

	.lang-option__mark {
		font-size: 9px;
		color: var(--accent);
		text-align: center;
	}
	.lang-option__label {
		font-size: 12px;
		letter-spacing: 1px;
	}
	.lang-option__native {
		opacity: 0.6;
		font-size: 11px;
	}
</style>
