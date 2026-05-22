<script lang="ts">
	import { t } from '$lib/i18n';
	let {
		message,
		onconfirm,
		oncancel,
	}: { message: string; onconfirm: () => void; oncancel: () => void } = $props();
</script>

<div class="dialog-backdrop" role="dialog" aria-modal="true">
	<div class="dialog" style="min-width:30ch">
		<div class="dialog__header">{t('confirm.header')}</div>
		<div class="dialog__body" style="padding:1em 1ch">
			<p class="warn">{message}</p>
		</div>
		<div class="dialog__footer">
			<div class="btn-row">
				<button class="btn btn--danger" onclick={onconfirm}>{t('action.yes')}</button>
				<!-- svelte-ignore a11y_autofocus -->
				<button class="btn" onclick={oncancel} autofocus>{t('action.no')}</button>
			</div>
		</div>
	</div>
</div>
