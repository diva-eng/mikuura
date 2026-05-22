<script lang="ts">
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import { backup as backupApi, type BackupLogEntry } from '$lib/api';
	import { setStatus } from '$lib/stores.svelte';
	import { fmtDate } from '$lib/utils';
	import { onMount } from 'svelte';
	import { t } from '$lib/i18n';

	let importing = $state(false);
	let confirmImport = $state(false);
	let importPayload = $state<unknown>(null);
	let fileInput: HTMLInputElement;
	let logEntries = $state<BackupLogEntry[]>([]);

	onMount(async () => {
		try {
			logEntries = await backupApi.log();
		} catch (_) {}
	});

	async function refreshLog() {
		try {
			logEntries = await backupApi.log();
		} catch (_) {}
	}

	function doExport() {
		window.location.href = backupApi.exportUrl();
		setStatus(t('status.export_started'), 'ok');
		setTimeout(refreshLog, 1500); // log entry appears shortly after download starts
	}

	async function onFileSelect(e: Event) {
		const file = (e.target as HTMLInputElement).files?.[0];
		if (!file) return;
		try {
			const text = await file.text();
			importPayload = JSON.parse(text);
			confirmImport = true;
		} catch {
			setStatus(t('status.invalid_json'), 'error');
		}
	}

	async function doImport() {
		confirmImport = false;
		importing = true;
		try {
			const res = await backupApi.import(importPayload);
			setStatus(t('status.import_done', { count: res.items_restored }), 'ok');
			importPayload = null;
			await refreshLog();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		} finally {
			importing = false;
		}
	}

	// F1/F2/F3/F5/F8/F9 are nav tabs — use F4/F6/F7 for page actions
	const fkeys = $derived([
		{ n: 4, label: t('backup.export_header'), action: doExport },
		{ n: 6, label: t('backup.fkey_import'), action: () => fileInput?.click() },
	]);
</script>

<Shell {fkeys}>
	<div style="padding:0.5em 1ch; overflow-y:auto; height:100%">
		<Panel title={t('backup.panel')}>
			<div style="padding:1em 1ch">
				<div
					style="border-bottom:1px solid var(--border); padding-bottom:1em; margin-bottom:1em"
				>
					<div class="accent" style="margin-bottom:0.5em">{t('backup.export_header')}</div>
					<p class="dim" style="font-size:0.85em; margin-bottom:0.5em">
						{t('backup.export_desc')}
					</p>
					<button class="btn btn--primary" onclick={doExport}>[F4] {t('backup.fkey_export')}</button
					>
				</div>

				<div>
					<div class="accent" style="margin-bottom:0.5em">{t('backup.import_header')}</div>
					<p class="warn" style="font-size:0.85em; margin-bottom:0.5em">
						{t('backup.import_warn')}
					</p>
					<p class="dim" style="font-size:0.85em; margin-bottom:0.5em">
						{t('backup.import_desc')}
					</p>
					<button class="btn" onclick={() => fileInput?.click()} disabled={importing}>
						[F6] {importing ? t('backup.importing') : t('backup.fkey_import')}
					</button>
				</div>
			</div>
		</Panel>

		<!-- H9: Backup operation history -->
		<Panel title={t('backup.history_panel')} meta={String(logEntries.length)}>
			<div style="padding:0.5em 1ch">
				{#if logEntries.length === 0}
					<div class="dim" style="font-size:0.85em">{t('backup.no_ops')}</div>
				{:else}
					<table style="width:100%; border-collapse:collapse; font-size:0.85em">
						<thead>
							<tr style="border-bottom:1px solid var(--border)">
								<th
									style="text-align:left; color:var(--accent); padding:2px 1ch; width:12ch"
									>{t('backup.col_date')}</th
								>
								<th
									style="text-align:left; color:var(--accent); padding:2px 1ch; width:10ch"
									>{t('backup.col_op')}</th
								>
								<th
									style="text-align:left; color:var(--accent); padding:2px 1ch; width:8ch"
									>{t('backup.col_items')}</th
								>
								<th style="text-align:left; color:var(--fg-dim); padding:2px 1ch"
									>{t('backup.col_file')}</th
								>
							</tr>
						</thead>
						<tbody>
							{#each logEntries as entry}
								<tr style="border-bottom:1px solid var(--border2)">
									<td style="color:var(--fg-dim); padding:2px 1ch"
										>{fmtDate(entry.created_at)}</td
									>
									<td
										class={entry.operation === 'EXPORT' ? 'ok' : 'warn'}
										style="padding:2px 1ch">
										{entry.operation === 'EXPORT' ? t('backup.op_export') : t('backup.op_import')}
									</td>
									<td style="color:var(--fg-bright); padding:2px 1ch"
										>{entry.item_count ?? '—'}</td
									>
									<td
										style="color:var(--fg-dim); padding:2px 1ch; max-width:30ch; overflow:hidden; text-overflow:ellipsis"
										>{entry.filename ?? entry.notes ?? '—'}</td
									>
								</tr>
							{/each}
						</tbody>
					</table>
				{/if}
			</div>
		</Panel>
	</div>
</Shell>

<input
	bind:this={fileInput}
	type="file"
	accept=".json"
	style="display:none"
	onchange={onFileSelect}
/>

{#if confirmImport}
	<Confirm
		message={t('backup.confirm_import')}
		onconfirm={doImport}
		oncancel={() => {
			confirmImport = false;
			importPayload = null;
		}}
	/>
{/if}
