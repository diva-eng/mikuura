<script lang="ts">
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import { locations as locsApi, type Location } from '$lib/api';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import { appState, setStatus } from '$lib/stores.svelte';
	import { registerKeys, inInput } from '$lib/keyboard';
	import { fmtDate } from '$lib/utils';

	let all = $state<Location[]>([]);
	let showForm = $state(false);
	let editLoc = $state<Location | null>(null);
	let delLoc = $state<Location | null>(null);
	let cursor = $state(0);

	let fname = $state('');
	let fcode = $state('');
	let fparent = $state('');
	let fnotes = $state('');
	let forder = $state('0');

	async function load() {
		all = await locsApi.list();
		appState.locations = all;
	}

	function openNew() {
		editLoc = null;
		fname = '';
		fcode = '';
		fparent = '';
		fnotes = '';
		forder = String(all.length + 1);
		showForm = true;
	}
	function openEdit(l: Location) {
		editLoc = l;
		fname = l.name;
		fcode = l.code ?? '';
		fparent = l.parent_id ?? '';
		fnotes = l.notes ?? '';
		forder = String(l.sort_order);
		showForm = true;
	}
	async function save() {
		try {
			const body = {
				name: fname,
				code: fcode || undefined,
				parent_id: fparent || undefined,
				notes: fnotes || undefined,
				sort_order: parseInt(forder),
			};
			if (editLoc) await locsApi.update(editLoc.id, body);
			else await locsApi.create(body);
			showForm = false;
			load();
			setStatus('Location saved', 'ok');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}
	async function doDelete() {
		if (!delLoc) return;
		try {
			await locsApi.delete(delLoc.id);
			setStatus('Deleted', 'ok');
			delLoc = null;
			load();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			delLoc = null;
		}
	}

	function parentName(id?: string) {
		return id ? (all.find((l) => l.id === id)?.name ?? id) : '—';
	}
	function indent(l: Location) {
		return l.parent_id ? '  ' : '';
	}

	onMount(() => {
		load();
		return registerKeys((e) => {
			if (inInput(e)) return false;
			if (e.key === 'ArrowUp') {
				cursor = Math.max(0, cursor - 1);
				return true;
			}
			if (e.key === 'ArrowDown') {
				cursor = Math.min(all.length - 1, cursor + 1);
				return true;
			}
			if (e.key === 'Delete' || e.key === 'Backspace') {
				if (all[cursor]) {
					delLoc = all[cursor];
					return true;
				}
			}
			if (e.key === 'Insert' || e.key === 'n') {
				openNew();
				return true;
			}
			if (e.key === 'Enter' || e.key === 'e') {
				if (all[cursor]) {
					openEdit(all[cursor]);
					return true;
				}
			}
			return false;
		});
	});

	// F1/F2/F3/F5/F8/F9 are nav tabs — use F4/F6/F7 for page actions
	const fkeys = [{ n: 4, label: 'NEW LOC', action: openNew }];
</script>

<Shell {fkeys}>
	<div style="padding:0.5em 1ch; overflow-y:auto; height:100%">
		<Panel title="LOCATIONS" meta={String(all.length)}>
			<table class="dtable">
				<thead
					><tr
						><th style="width:30px">#</th><th>NAME</th><th style="width:80px">CODE</th
						><th style="width:110px">PARENT</th><th>NOTES</th><th style="width:90px"
							>UPDATED</th
						><th style="width:90px">ACTIONS</th></tr
					></thead
				>
				<tbody>
					{#each all as l, i}
						<tr class={cursor === i ? 'selected' : ''} onclick={() => (cursor = i)}>
							<td class="dim">{l.sort_order}</td>
							<td class="bright">{indent(l)}{l.name}</td>
							<td class="accent" style="font-size:0.85em">{l.code ?? ''}</td>
							<td class="dim" style="font-size:0.85em">{parentName(l.parent_id)}</td>
							<td class="dim truncate" style="font-size:0.85em">{l.notes ?? ''}</td>
							<td class="dim" style="font-size:0.85em">{fmtDate(l.updated_at)}</td>
							<td>
								<button
									class="btn"
									style="font-size:0.75em;padding:0 1ch"
									onclick={() => openEdit(l)}>EDIT</button
								>
								<button
									class="btn btn--danger"
									style="font-size:0.75em;padding:0 1ch"
									onclick={() => (delLoc = l)}>DEL</button
								>
							</td>
						</tr>
					{/each}
					{#if all.length === 0}
						<tr
							><td colspan="6" class="dim" style="text-align:center;padding:2em"
								>NO LOCATIONS — [F4] TO ADD ONE</td
							></tr
						>
					{/if}
				</tbody>
			</table>
		</Panel>
		<div style="margin-top:0.5em">
			<button class="btn" onclick={openNew}>[F4] NEW LOCATION</button>
		</div>
	</div>
</Shell>

{#if showForm}
	<Dialog title={editLoc ? 'EDIT LOCATION' : 'NEW LOCATION'} onclose={() => (showForm = false)}>
		<!-- svelte-ignore a11y_autofocus -->
		<div class="field-row">
			<label for="lf-name">NAME <span class="req">*</span></label><input
				id="lf-name"
				type="text"
				bind:value={fname}
				autofocus
			/>
		</div>
		<div class="field-row">
			<label for="lf-code">CODE</label><input
				id="lf-code"
				type="text"
				bind:value={fcode}
				placeholder="e.g. SHELF-A-2"
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>PARENT</label>
			<DosSelect
				bind:value={fparent}
				options={[
					{ value: '', label: '— top level —' },
					...all
						.filter((l) => l.id !== editLoc?.id)
						.map((l) => ({
							value: l.id,
							label: l.code ? `${l.code}  ${l.name}` : l.name,
						})),
				]}
			/>
		</div>
		<div class="field-row">
			<label for="lf-notes">NOTES</label><input
				id="lf-notes"
				type="text"
				bind:value={fnotes}
			/>
		</div>
		<div class="field-row">
			<label for="lf-order">SORT ORDER</label><input
				id="lf-order"
				type="number"
				bind:value={forder}
			/>
		</div>
		{#snippet footer()}<div class="btn-row">
				<button class="btn btn--primary" onclick={save}>SAVE</button>
				<button class="btn" onclick={() => (showForm = false)}>CANCEL</button>
			</div>{/snippet}
	</Dialog>
{/if}

{#if delLoc}
	<Confirm
		message="Delete location '{delLoc.name}'?"
		onconfirm={doDelete}
		oncancel={() => (delLoc = null)}
	/>
{/if}
