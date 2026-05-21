<script lang="ts">
	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';
	let {
		title,
		onclose,
		children,
		footer,
	}: {
		title: string;
		onclose?: () => void;
		children?: Snippet;
		footer?: Snippet;
	} = $props();

	let el: HTMLDivElement;
	onMount(() => {
		el?.querySelector<HTMLElement>('input,select,button,textarea')?.focus();
	});

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.stopPropagation();
			onclose?.();
		}
	}
</script>

<div class="dialog-backdrop" role="dialog" aria-modal="true" tabindex="-1" onkeydown={keydown}>
	<div class="dialog" bind:this={el}>
		<div class="dialog__header">{title}</div>
		<div class="dialog__body">{@render children?.()}</div>
		<div class="dialog__footer">{@render footer?.()}</div>
	</div>
</div>
