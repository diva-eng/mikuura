<script lang="ts">
	import { onMount } from 'svelte';
	import qrcode from 'qrcode-generator';
	import { registerKeys, PRI_DIALOG } from '$lib/keyboard';
	import { t } from '$lib/i18n';

	let { assetTag, onclose }: { assetTag: string; onclose: () => void } = $props();

	// Half-block rendering: each char = 1 module wide × 2 modules tall → square cells
	// ▀ = top dark / bottom light
	// ▄ = top light / bottom dark
	// █ = both dark
	//   = both light
	const lines = $derived.by(() => {
		const qr = qrcode(0, 'M');
		qr.addData(assetTag);
		qr.make();
		const n = qr.getModuleCount();
		const Q = 4; // quiet zone

		function dark(r: number, c: number): boolean {
			return r >= 0 && r < n && c >= 0 && c < n && qr.isDark(r, c);
		}

		const rows: string[] = [];
		for (let r = -Q; r < n + Q; r += 2) {
			let line = '';
			for (let c = -Q; c < n + Q; c++) {
				const top = dark(r, c);
				const bot = dark(r + 1, c);
				line += top && bot ? '█' : top ? '▀' : bot ? '▄' : ' ';
			}
			rows.push(line);
		}
		return rows;
	});

	onMount(() =>
		registerKeys((e) => {
			if (e.key === 'Escape' || e.key === 'Enter') {
				onclose();
				return true;
			}
			return false;
		}, PRI_DIALOG)
	);
</script>

<div class="dialog-backdrop" role="dialog" aria-modal="true">
	<div class="dialog">
		<div class="dialog__header">── QR CODE: {assetTag} ──</div>
		<div
			class="dialog__body"
			style="padding:0.75em 1ch; display:flex; flex-direction:column; align-items:center; gap:0.5em"
		>
			<pre
				style="
				font-family: 'Courier New', Courier, monospace;
				font-size: 13px;
				line-height: 1;
				letter-spacing: 0;
				color: var(--fg-bright);
				background: var(--bg);
				margin: 0;
				display: block;
			">{lines.join('\n')}</pre>
			<div class="dim" style="font-size:12px; letter-spacing:1px">{assetTag}</div>
		</div>
		<div class="dialog__footer">
			<div class="btn-row">
				<!-- svelte-ignore a11y_autofocus -->
				<button class="btn" autofocus onclick={onclose}>{t('qr.close')}</button>
			</div>
		</div>
	</div>
</div>
