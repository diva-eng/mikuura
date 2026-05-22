<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { t } from '$lib/i18n';
	import type { IScannerControls } from '@zxing/browser';

	let { onscanned, onclose }: { onscanned: (code: string) => void; onclose: () => void } =
		$props();

	let video: HTMLVideoElement;
	let status = $state<'initializing' | 'scanning' | 'denied'>('initializing');
	let controls: IScannerControls | null = null;

	onMount(async () => {
		try {
			// Dynamic import — keeps bundle size down and avoids SSR issues
			const { BrowserMultiFormatReader } = await import('@zxing/browser');
			const { NotFoundException } = await import('@zxing/library');

			const reader = new BrowserMultiFormatReader();
			// decodeFromVideoDevice streams continuously from the default camera.
			// The callback fires on every successful decode or error.
			controls = await reader.decodeFromVideoDevice(
				undefined, // undefined = default/environment camera
				video,
				(result, err) => {
					if (result) {
						onscanned(result.getText());
						controls?.stop();
						onclose();
						return;
					}
					// NotFoundException just means no code in this frame — ignore it
					if (err && !(err instanceof NotFoundException)) {
						// Real errors (camera denied, etc.) surface here
						status = 'denied';
						controls?.stop();
					}
				}
			);

			status = 'scanning';
		} catch {
			status = 'denied';
		}
	});

	onDestroy(() => {
		controls?.stop();
	});

	function keydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			e.stopPropagation();
			onclose();
		}
	}

	const statusText = $derived(
		status === 'initializing'
			? t('scanner.initializing')
			: status === 'denied'
				? t('scanner.denied')
				: t('scanner.scanning')
	);
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="dialog-backdrop" role="dialog" aria-modal="true" tabindex="-1" onkeydown={keydown}>
	<div class="dialog scanner-dialog">
		<div class="dialog__header">{t('scanner.title')}</div>

		<div class="dialog__body scanner-body">
			<div class="viewfinder">
				<!-- svelte-ignore a11y_media_has_caption -->
				<video bind:this={video} class="viewfinder__video" playsinline></video>
				{#if status === 'scanning'}
					<div class="scanline"></div>
				{/if}
				<!-- Corner bracket overlays for DOS aesthetic -->
				<div class="corner corner--tl"></div>
				<div class="corner corner--tr"></div>
				<div class="corner corner--bl"></div>
				<div class="corner corner--br"></div>
			</div>

			<div class="scanner-status">
				<span class="accent">{statusText}</span>
				{#if status === 'scanning'}
					<span class="dim" style="margin-top:4px; font-size:0.85em">{t('scanner.aim')}</span>
				{/if}
				{#if status === 'denied'}
					<span class="dim" style="margin-top:4px; font-size:0.85em">
						{t('scanner.denied_hint')}
					</span>
				{/if}
			</div>
		</div>

		<div class="dialog__footer">
			<div class="btn-row">
				<button class="btn" onclick={onclose}>{t('qr.close')}</button>
			</div>
		</div>
	</div>
</div>

<style>
	.scanner-dialog {
		width: min(360px, 90vw);
	}

	.scanner-body {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		padding: 12px 12px 8px;
	}

	/* ── Viewfinder ── */
	.viewfinder {
		position: relative;
		width: 100%;
		aspect-ratio: 4 / 3;
		background: #000;
		border: 1px solid var(--border);
		overflow: hidden;
	}

	.viewfinder__video {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	/* ── Animated scan line ── */
	.scanline {
		position: absolute;
		left: 0;
		right: 0;
		height: 2px;
		background: var(--accent);
		opacity: 0.85;
		animation: scanline 2s linear infinite;
		pointer-events: none;
	}

	@keyframes scanline {
		0% {
			top: 0%;
		}
		100% {
			top: 100%;
		}
	}

	/* ── Corner brackets (DOS targeting reticle) ── */
	.corner {
		position: absolute;
		width: 16px;
		height: 16px;
		border-color: var(--accent);
		border-style: solid;
		opacity: 0.9;
	}
	.corner--tl { top: 6px; left: 6px;  border-width: 2px 0 0 2px; }
	.corner--tr { top: 6px; right: 6px; border-width: 2px 2px 0 0; }
	.corner--bl { bottom: 6px; left: 6px;  border-width: 0 0 2px 2px; }
	.corner--br { bottom: 6px; right: 6px; border-width: 0 2px 2px 0; }

	/* ── Status area ── */
	.scanner-status {
		display: flex;
		flex-direction: column;
		align-items: center;
		font-family: var(--font);
		font-size: 13px;
		letter-spacing: 1px;
		text-align: center;
		min-height: 2.5em;
	}
</style>
