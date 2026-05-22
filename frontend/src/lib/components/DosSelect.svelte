<script lang="ts">
	import { t } from '$lib/i18n';

	interface Opt {
		value: string;
		label: string;
	}

	let {
		value = $bindable(''),
		options = [] as Opt[],
		onchange = undefined as (() => void) | undefined,
		style = '',
		placeholder = '',
	}: {
		value?: string;
		options: Opt[];
		onchange?: () => void;
		style?: string;
		placeholder?: string;
	} = $props();

	const effectivePlaceholder = $derived(placeholder || t('select.placeholder'));

	let open = $state(false);
	let hiIdx = $state(0);
	let menuPos = $state({ top: 0, left: 0, width: 0, above: false });
	let triggerEl: HTMLButtonElement;

	const selectedLabel = $derived(options.find((o) => o.value === value)?.label ?? effectivePlaceholder);

	function openMenu() {
		const rect = triggerEl.getBoundingClientRect();
		const rowH = 22;
		const menuH = options.length * rowH + 4;
		const spaceBelow = window.innerHeight - rect.bottom;
		const above = spaceBelow < menuH && rect.top > spaceBelow;
		const menuW = Math.max(rect.width, 160);
		const overflowsRight = rect.left + menuW > window.innerWidth;
		menuPos = {
			top: above ? rect.top - menuH - 2 : rect.bottom + 2,
			left: Math.max(0, overflowsRight ? rect.right - menuW : rect.left),
			width: menuW,
			above,
		};
		hiIdx = Math.max(
			0,
			options.findIndex((o) => o.value === value)
		);
		open = true;
	}

	function closeMenu() {
		open = false;
	}

	function pick(val: string) {
		value = val;
		open = false;
		onchange?.();
	}

	function onTriggerKey(e: KeyboardEvent) {
		if (open) return;
		if (e.key === 'Enter' || e.key === ' ' || e.key === 'ArrowDown') {
			e.preventDefault();
			openMenu();
		}
	}

	function onMenuKey(e: KeyboardEvent) {
		switch (e.key) {
			case 'ArrowDown':
				e.preventDefault();
				hiIdx = Math.min(hiIdx + 1, options.length - 1);
				break;
			case 'ArrowUp':
				e.preventDefault();
				hiIdx = Math.max(hiIdx - 1, 0);
				break;
			case 'Enter':
				e.preventDefault();
				pick(options[hiIdx]?.value ?? '');
				break;
			case 'Escape':
			case 'Tab':
				e.preventDefault();
				closeMenu();
				triggerEl?.focus();
				break;
		}
	}

	function onWindowClick(e: MouseEvent) {
		if (!open) return;
		const t = e.target as HTMLElement;
		if (!triggerEl?.contains(t) && !t.closest('.dos-select__menu')) closeMenu();
	}

	function onWindowKey(e: KeyboardEvent) {
		if (open && e.key === 'Escape') closeMenu();
	}
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKey} />

<!-- Trigger button -->
<button
	bind:this={triggerEl}
	class="dos-select__trigger"
	{style}
	type="button"
	onclick={() => (open ? closeMenu() : openMenu())}
	onkeydown={onTriggerKey}
	aria-haspopup="listbox"
	aria-expanded={open}
>
	<span class="dos-select__value">{selectedLabel.toUpperCase()}</span>
	<span class="dos-select__arrow">{open ? '▲' : '▼'}</span>
</button>

<!-- Floating menu — fixed so it escapes any overflow:hidden parent -->
{#if open}
	<!-- svelte-ignore a11y_interactive_supports_focus -->
	<div
		class="dos-select__menu"
		style="top:{menuPos.top}px; left:{menuPos.left}px; min-width:{menuPos.width}px"
		role="listbox"
		onkeydown={onMenuKey}
	>
		<div class="dos-select__menu-inner">
			{#each options as opt, i}
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<div
					class="dos-select__option {i === hiIdx
						? 'dos-select__option--hi'
						: ''} {opt.value === value ? 'dos-select__option--sel' : ''}"
					role="option"
					aria-selected={opt.value === value}
					onmouseenter={() => (hiIdx = i)}
					onclick={() => pick(opt.value)}
				>
					<span class="dos-select__mark">{opt.value === value ? '►' : ' '}</span>
					{opt.label.toUpperCase()}
				</div>
			{/each}
		</div>
	</div>
{/if}
