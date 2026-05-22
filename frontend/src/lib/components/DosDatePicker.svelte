<script lang="ts">
	import { t } from '$lib/i18n';

	let {
		value = $bindable(''),
		placeholder = '',
	}: {
		value?: string;
		placeholder?: string;
	} = $props();

	// Reactive so they update when locale changes
	const effectivePlaceholder = $derived(placeholder || t('picker.none'));

	let open = $state(false);
	let viewYear = $state(0);
	let viewMonth = $state(1); // 1-12
	let hoveredDay = $state(0);
	let triggerEl: HTMLButtonElement;
	let menuPos = $state({ top: 0, left: 0, width: 0, above: false });

	const MONTHS = $derived([
		t('month.jan'), t('month.feb'), t('month.mar'), t('month.apr'),
		t('month.may'), t('month.jun'), t('month.jul'), t('month.aug'),
		t('month.sep'), t('month.oct'), t('month.nov'), t('month.dec'),
	]);
	const DOW = $derived([
		t('day.su'), t('day.mo'), t('day.tu'), t('day.we'),
		t('day.th'), t('day.fr'), t('day.sa'),
	]);

	// ── helpers ──────────────────────────────────────────────────────────────
	function parseVal(v: string): { y: number; m: number; d: number } | null {
		if (/^\d{4}-\d{2}-\d{2}$/.test(v)) {
			const [y, m, d] = v.split('-').map(Number);
			return { y, m, d };
		}
		return null;
	}

	const displayVal = $derived(() => {
		const p = parseVal(value);
		return p
			? `${p.y}-${String(p.m).padStart(2, '0')}-${String(p.d).padStart(2, '0')}`
			: effectivePlaceholder;
	});

	// ── calendar grid ─────────────────────────────────────────────────────────
	const calGrid = $derived.by(() => {
		const firstDow = new Date(viewYear, viewMonth - 1, 1).getDay(); // 0=Sun
		const daysInMonth = new Date(viewYear, viewMonth, 0).getDate();
		const cells: (number | null)[] = Array(firstDow).fill(null);
		for (let d = 1; d <= daysInMonth; d++) cells.push(d);
		while (cells.length % 7 !== 0) cells.push(null);
		const weeks: (number | null)[][] = [];
		for (let i = 0; i < cells.length; i += 7) weeks.push(cells.slice(i, i + 7));
		return weeks;
	});

	const selParsed = $derived(parseVal(value));

	function isSelected(day: number) {
		return (
			selParsed !== null &&
			selParsed.y === viewYear &&
			selParsed.m === viewMonth &&
			selParsed.d === day
		);
	}

	// ── open / close ──────────────────────────────────────────────────────────
	function openPicker() {
		const p = parseVal(value);
		const now = new Date();
		viewYear = p ? p.y : now.getFullYear();
		viewMonth = p ? p.m : now.getMonth() + 1;
		hoveredDay = p ? p.d : 0;

		const rect = triggerEl.getBoundingClientRect();
		const menuH = 220; // approx height
		const spaceB = window.innerHeight - rect.bottom;
		const above = spaceB < menuH && rect.top > spaceB;
		menuPos = {
			top: above ? rect.top - menuH - 2 : rect.bottom + 2,
			left: rect.left,
			width: Math.max(rect.width, 196),
			above,
		};
		open = true;
	}

	function closePicker() {
		open = false;
	}

	// ── interactions ─────────────────────────────────────────────────────────
	function selectDay(day: number) {
		value = `${viewYear}-${String(viewMonth).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
		closePicker();
	}

	function prevMonth() {
		if (viewMonth === 1) {
			viewMonth = 12;
			viewYear--;
		} else viewMonth--;
		hoveredDay = 0;
	}
	function nextMonth() {
		if (viewMonth === 12) {
			viewMonth = 1;
			viewYear++;
		} else viewMonth++;
		hoveredDay = 0;
	}

	function clearDate() {
		value = '';
		closePicker();
	}
	function setToday() {
		const now = new Date();
		value = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;
		closePicker();
	}

	// ── global close helpers ─────────────────────────────────────────────────
	function onWindowClick(e: MouseEvent) {
		if (!open) return;
		const t = e.target as HTMLElement;
		if (!triggerEl?.contains(t) && !t.closest('.ddp__menu')) closePicker();
	}
	function onWindowKey(e: KeyboardEvent) {
		if (open && e.key === 'Escape') {
			closePicker();
			triggerEl?.focus();
		}
	}
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKey} />

<!-- ── trigger ──────────────────────────────────────────────────────────── -->
<button
	bind:this={triggerEl}
	class="dos-select__trigger"
	type="button"
	onclick={() => (open ? closePicker() : openPicker())}
	aria-haspopup="dialog"
	aria-expanded={open}
>
	<span class="dos-select__value">{displayVal()}</span>
	<span class="dos-select__arrow">{open ? '▲' : '▼'}</span>
</button>

<!-- ── floating calendar ────────────────────────────────────────────────── -->
{#if open}
	<div
		class="ddp__menu"
		style="top:{menuPos.top}px; left:{menuPos.left}px; min-width:{menuPos.width}px"
		role="dialog"
		aria-modal="false"
		tabindex="-1"
		onkeydown={(e) => {
			if (e.key === 'Escape') {
				closePicker();
				triggerEl?.focus();
			}
		}}
	>
		<!-- month navigation -->
		<div class="ddp__header">
			<button type="button" class="ddp__nav" onclick={prevMonth} title="Prev month">◄</button>
			<span class="accent" style="letter-spacing:1px">{MONTHS[viewMonth - 1]} {viewYear}</span
			>
			<button type="button" class="ddp__nav" onclick={nextMonth} title="Next month">►</button>
		</div>

		<!-- day-of-week row -->
		<div class="ddp__dow">
			{#each DOW as d}<span>{d}</span>{/each}
		</div>

		<!-- weeks -->
		{#each calGrid as week}
			<div class="ddp__week">
				{#each week as day}
					{#if day}
						<button
							type="button"
							class="ddp__day {isSelected(day) ? 'ddp__day--sel' : ''} {hoveredDay ===
							day
								? 'ddp__day--hi'
								: ''}"
							onmouseenter={() => (hoveredDay = day)}
							onclick={() => selectDay(day)}>{day}</button
						>
					{:else}
						<span class="ddp__day ddp__day--empty"></span>
					{/if}
				{/each}
			</div>
		{/each}

		<!-- footer -->
		<div class="ddp__footer">
			<button
				type="button"
				class="btn"
				style="font-size:0.78em;padding:0 1ch"
				onclick={clearDate}>{t('action.clear')}</button
			>
			<button
				type="button"
				class="btn"
				style="font-size:0.78em;padding:0 1ch"
				onclick={setToday}>{t('action.today')}</button
			>
		</div>
	</div>
{/if}

<style>
	.ddp__menu {
		position: fixed;
		z-index: 9999;
		background: var(--bg);
		border: 1px solid var(--accent);
		font-family: var(--font);
		padding: 4px;
		box-shadow: 2px 2px 0 var(--accent);
	}

	.ddp__header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 2px 2px 4px;
		border-bottom: 1px solid var(--border);
		margin-bottom: 4px;
		font-size: 0.88em;
	}

	.ddp__nav {
		background: none;
		border: none;
		color: var(--accent);
		cursor: pointer;
		font-family: var(--font);
		font-size: 1em;
		padding: 0 4px;
		line-height: 1;
	}
	.ddp__nav:hover {
		color: var(--fg-bright);
	}

	.ddp__dow {
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		text-align: center;
		color: var(--fg-dim);
		font-size: 0.78em;
		margin-bottom: 2px;
	}

	.ddp__week {
		display: grid;
		grid-template-columns: repeat(7, 1fr);
	}

	.ddp__day {
		background: none;
		border: 1px solid transparent;
		color: var(--fg);
		cursor: pointer;
		font-family: var(--font);
		font-size: 0.82em;
		line-height: 1.5;
		padding: 0;
		text-align: center;
		width: 100%;
	}
	.ddp__day--empty {
		cursor: default;
	}
	.ddp__day--hi {
		border-color: var(--border);
		color: var(--fg-bright);
	}
	.ddp__day--sel {
		background: var(--accent);
		color: var(--bg);
		border-color: var(--accent);
	}

	.ddp__footer {
		display: flex;
		gap: 4px;
		justify-content: flex-end;
		margin-top: 4px;
		padding-top: 4px;
		border-top: 1px solid var(--border);
	}
</style>
