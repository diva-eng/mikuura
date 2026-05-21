<script lang="ts">
	import type { Snippet } from 'svelte';
	let {
		title = '',
		meta = '',
		children,
	}: {
		title?: string;
		meta?: string;
		children?: Snippet;
	} = $props();
</script>

<div class="panel">
	{#if title}
		<div class="panel__header">
			<span class="panel__header-title">{title}</span>
			{#if meta}<span class="panel__header-meta">{meta}</span>{/if}
		</div>
	{/if}
	<div class="panel__body">
		{@render children?.()}
	</div>
</div>
