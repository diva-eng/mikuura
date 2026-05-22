<script lang="ts">
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import { keys as keysApi, type ApiKey } from '$lib/api';
	import { setStatus } from '$lib/stores.svelte';
	import DosDatePicker from '$lib/components/DosDatePicker.svelte';
	import { t } from '$lib/i18n';

	let all = $state<ApiKey[]>([]);
	let newLabel = $state('');
	let newExpiry = $state('');
	let newScope = $state('full');
	let createdKey = $state('');
	let delTarget = $state<ApiKey | null>(null);

	const scopeOptions = ['full', 'read'];

	async function load() {
		all = await keysApi.list();
	}

	async function create() {
		if (!newLabel.trim()) return;
		try {
			const body: { label: string; expires_at?: string; scope?: string } = {
				label: newLabel.trim(),
				scope: newScope,
			};
			if (newExpiry)
				body.expires_at = new Date(newExpiry).toISOString().replace('.000Z', 'Z');
			const res = await keysApi.create(body);
			createdKey = (res as ApiKey & { key: string }).key;
			newLabel = '';
			newExpiry = '';
			newScope = 'full';
			load();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	async function doDelete() {
		if (!delTarget) return;
		try {
			await keysApi.delete(delTarget.id);
			delTarget = null;
			load();
			setStatus('Key deleted', 'ok');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			delTarget = null;
		}
	}

	async function copyToClipboard(text: string) {
		try {
			await navigator.clipboard.writeText(text);
			setStatus(t('status.copied'), 'ok');
		} catch {
			// Fallback for non-secure contexts or browsers that block the Clipboard API
			const ta = document.createElement('textarea');
			ta.value = text;
			ta.style.cssText = 'position:fixed;top:-9999px;left:-9999px;opacity:0';
			document.body.appendChild(ta);
			ta.focus();
			ta.select();
			const ok = document.execCommand('copy');
			document.body.removeChild(ta);
			if (ok) setStatus(t('status.copied'), 'ok');
			else setStatus(t('status.copy_failed'), 'error');
		}
	}

	onMount(load);

	const fkeys: { n: number; label: string; action: () => void }[] = [];
</script>

<Shell {fkeys}>
	<div style="padding:0.5em 1ch; overflow-y:auto; height:100%">
		<Panel title={t('keys.panel')} meta={String(all.length)}>
			<div style="padding:0.5em 1ch">
				<p class="dim" style="font-size:0.85em; margin-bottom:0.5em">
					{t('keys.desc')}
				</p>

				{#if createdKey}
					<div
						style="border:1px solid var(--ok); padding:0.5em 1ch; margin-bottom:1em; background:#001800"
					>
						<div class="ok" style="margin-bottom:4px">
							{t('keys.created_banner')}
						</div>
						<div class="bright" style="word-break:break-all">{createdKey}</div>
						<button
							class="btn"
							style="margin-top:4px; font-size:0.8em"
							onclick={() => copyToClipboard(createdKey)}
						>
							{t('action.copy')}
						</button>
						<button
							class="btn"
							style="margin-top:4px; font-size:0.8em; margin-left:1ch"
							onclick={() => (createdKey = '')}>{t('action.dismiss')}</button
						>
					</div>
				{/if}

				<div
					style="display:grid; grid-template-columns:1fr 18ch 10ch auto; gap:1ch; margin-bottom:1em; align-items:center"
				>
					<input
						id="key-label"
						type="text"
						bind:value={newLabel}
						placeholder={t('keys.label_ph')}
						onkeydown={(e) => e.key === 'Enter' && create()}
					/>
					<DosDatePicker bind:value={newExpiry} placeholder={t('keys.expiry_ph')} />
					<select
						id="key-scope"
						bind:value={newScope}
						class="dos-select"
						style="font-family:inherit; background:var(--bg); color:var(--fg); border:1px solid var(--border); padding:2px 4px"
					>
						{#each scopeOptions as s}
							<option value={s}>{s === 'full' ? t('keys.scope_full') : t('keys.scope_read')}</option>
						{/each}
					</select>
					<button class="btn btn--primary" onclick={create}>{t('action.create')}</button>
				</div>

				<table class="dtable">
					<thead
						><tr
							><th>{t('keys.col_label')}</th><th style="width:130px">{t('keys.col_prefix')}</th><th style="width:55px"
								>{t('keys.col_scope')}</th
							><th style="width:90px">{t('keys.col_expires')}</th><th style="width:90px">{t('keys.col_last_used')}</th
							><th style="width:90px">{t('keys.col_created')}</th><th style="width:50px"></th></tr
						></thead
					>
					<tbody>
						{#each all as k}
							{@const expired =
								k.expires_at && k.expires_at < new Date().toISOString()}
							<tr class={expired ? 'dim' : ''}>
								<td class="bright"
									>{k.label}{#if expired}
										<span class="err" style="font-size:0.75em">{t('keys.expired_badge')}</span
										>{/if}</td
								>
								<td class="accent" style="font-size:0.85em">{k.key_prefix}...</td>
								<td class="dim" style="font-size:0.85em">{k.scope}</td>
								<td class="dim" style="font-size:0.85em"
									>{k.expires_at?.slice(0, 10) ?? '—'}</td
								>
								<td class="dim" style="font-size:0.85em"
									>{k.last_used_at?.slice(0, 10) ?? '—'}</td
								>
								<td class="dim" style="font-size:0.85em"
									>{k.created_at.slice(0, 10)}</td
								>
								<td
									><button
										class="btn btn--danger"
										style="font-size:0.75em;padding:0 1ch"
										onclick={() => (delTarget = k)}>{t('action.del')}</button
									></td
								>
							</tr>
						{/each}
						{#if all.length === 0}
							<tr
								><td colspan="7" class="dim" style="text-align:center;padding:1em"
									>{t('keys.empty')}</td
								></tr
							>
						{/if}
					</tbody>
				</table>
			</div>
		</Panel>
	</div>
</Shell>

{#if delTarget}
	<Confirm
		message={t('keys.confirm_revoke', { label: delTarget.label })}
		onconfirm={doDelete}
		oncancel={() => (delTarget = null)}
	/>
{/if}
