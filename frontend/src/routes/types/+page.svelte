<script lang="ts">
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import {
		types as typesApi,
		fields as fieldsApi,
		type ItemType,
		type Field,
		type CreateFieldBody,
		type UpdateFieldBody,
	} from '$lib/api';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import { appState, setStatus } from '$lib/stores.svelte';

	let allTypes = $state<ItemType[]>([]);
	let activeType = $state<ItemType | null>(null);
	let typeFields = $state<Field[]>([]);
	let cursor = $state(0);
	let showTypeForm = $state(false);
	let showFieldForm = $state(false);
	let editType = $state<ItemType | null>(null);
	let editField = $state<Field | null>(null);
	let delType = $state<ItemType | null>(null);
	let delField = $state<Field | null>(null);

	// Type form
	let fname = $state('');
	let fslug = $state('');
	let forder = $state('0');
	// Field form
	let ffKey = $state('');
	let ffLabel = $state('');
	let ffType = $state('text');
	let ffOptions = $state('');
	let ffRequired = $state(false);
	let ffOrder = $state('0');
	const fieldTypes = [
		'text',
		'number',
		'select',
		'multi-select',
		'date',
		'bool',
		'textarea',
		'url',
		'color',
	];

	async function loadTypes() {
		allTypes = await typesApi.list();
		appState.itemTypes = allTypes;
		if (allTypes[cursor]) selectType(allTypes[cursor]);
	}

	async function selectType(t: ItemType) {
		activeType = t;
		typeFields = await fieldsApi.list(t.id);
	}

	function openNewType() {
		editType = null;
		fname = '';
		fslug = '';
		forder = String(allTypes.length + 1);
		showTypeForm = true;
	}
	function openEditType(t: ItemType) {
		editType = t;
		fname = t.name;
		fslug = t.slug;
		forder = String(t.sort_order);
		showTypeForm = true;
	}
	async function saveType() {
		try {
			if (editType)
				await typesApi.update(editType.id, { name: fname, sort_order: parseInt(forder) });
			else await typesApi.create({ name: fname, slug: fslug, sort_order: parseInt(forder) });
			showTypeForm = false;
			loadTypes();
			setStatus('Type saved', 'ok');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	function openNewField() {
		editField = null;
		ffKey = '';
		ffLabel = '';
		ffType = 'text';
		ffOptions = '';
		ffRequired = false;
		ffOrder = String(typeFields.length + 1);
		showFieldForm = true;
	}
	function openEditField(f: Field) {
		editField = f;
		ffKey = f.key;
		ffLabel = f.label;
		ffType = f.field_type;
		ffOptions = f.options ? JSON.parse(f.options).join('\n') : '';
		ffRequired = f.required === 1;
		ffOrder = String(f.sort_order);
		showFieldForm = true;
	}
	async function saveField() {
		if (!activeType) return;
		try {
			const opts = ffOptions.trim()
				? ffOptions
						.split('\n')
						.map((s) => s.trim())
						.filter(Boolean)
				: undefined;
			if (editField) {
				const body: UpdateFieldBody = {
					label: ffLabel,
					options: opts,
					required: ffRequired,
					sort_order: parseInt(ffOrder),
				};
				await fieldsApi.update(activeType.id, editField.id, body);
			} else {
				const body: CreateFieldBody = {
					key: ffKey,
					label: ffLabel,
					field_type: ffType,
					options: opts,
					required: ffRequired,
					sort_order: parseInt(ffOrder),
				};
				await fieldsApi.create(activeType.id, body);
			}
			showFieldForm = false;
			typeFields = await fieldsApi.list(activeType.id);
			setStatus('Field saved', 'ok');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	async function doDeleteType() {
		if (!delType) return;
		try {
			await typesApi.delete(delType.id);
			setStatus('Type deleted', 'ok');
			delType = null;
			loadTypes();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			delType = null;
		}
	}
	async function doDeleteField() {
		if (!delField || !activeType) return;
		try {
			await fieldsApi.delete(activeType.id, delField.id);
			delField = null;
			typeFields = await fieldsApi.list(activeType.id);
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			delField = null;
		}
	}

	onMount(loadTypes);

	// F1/F2/F3/F5/F8/F9 are nav tabs — use F4/F6/F7 for page actions
	const fkeys = [
		{ n: 4, label: 'NEW TYPE', action: openNewType },
		{ n: 6, label: 'NEW FIELD', action: () => activeType && openNewField() },
	];
</script>

<Shell {fkeys}>
	<div style="display:grid; grid-template-columns:250px 1fr; height:100%; overflow:hidden">
		<!-- Type list -->
		<div style="border-right:1px solid var(--border); overflow-y:auto">
			<Panel title="ITEM TYPES" meta={String(allTypes.length)}>
				<table class="dtable">
					<colgroup>
						<col style="width:28px" />
						<!-- # -->
						<col style="width:55%" />
						<!-- NAME -->
						<col />
						<!-- SLUG fills rest -->
					</colgroup>
					<thead><tr><th>#</th><th>NAME</th><th>SLUG</th></tr></thead>
					<tbody>
						{#each allTypes as t, i}
							<tr
								class={activeType?.id === t.id ? 'selected' : ''}
								onclick={() => {
									cursor = i;
									selectType(t);
								}}
							>
								<td class="dim" style="width:3ch">{t.sort_order}</td>
								<td class="bright truncate">{t.name}</td>
								<td class="dim truncate" style="font-size:0.8em">{t.slug}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</Panel>
			<div style="padding:0.5em 1ch; display:flex; gap:1ch">
				<button class="btn" onclick={openNewType}>[F2] NEW TYPE</button>
				{#if activeType}
					<button class="btn" onclick={() => openEditType(activeType!)}>EDIT</button>
					<button class="btn btn--danger" onclick={() => (delType = activeType)}
						>DEL</button
					>
				{/if}
			</div>
		</div>

		<!-- Fields for selected type -->
		<div style="overflow-y:auto; display:flex; flex-direction:column">
			{#if activeType}
				<Panel title="FIELDS — {activeType.name}" meta="{typeFields.length} FIELDS">
					<table class="dtable">
						<thead
							><tr
								><th>#</th><th>KEY</th><th>LABEL</th><th>TYPE</th><th>REQ</th><th
									>OPTIONS</th
								></tr
							></thead
						>
						<tbody>
							{#each typeFields as f}
								<tr onclick={() => openEditField(f)}>
									<td class="dim" style="width:3ch">{f.sort_order}</td>
									<td class="accent" style="width:14ch">{f.key}</td>
									<td class="bright">{f.label}</td>
									<td class="dim" style="width:10ch">{f.field_type}</td>
									<td style="width:4ch">{f.required ? 'Y' : ''}</td>
									<td class="dim truncate" style="font-size:0.8em"
										>{f.options ?? ''}</td
									>
								</tr>
							{/each}
							{#if typeFields.length === 0}
								<tr
									><td
										colspan="6"
										class="dim"
										style="text-align:center;padding:1em"
										>NO CUSTOM FIELDS — [F3] TO ADD</td
									></tr
								>
							{/if}
						</tbody>
					</table>
				</Panel>
				<div style="padding:0.5em 1ch; display:flex; gap:1ch">
					<button class="btn" onclick={openNewField}>[F3] NEW FIELD</button>
				</div>
			{:else}
				<div class="dim" style="padding:2em; text-align:center">
					SELECT A TYPE TO MANAGE FIELDS
				</div>
			{/if}
		</div>
	</div>
</Shell>

{#if showTypeForm}
	<Dialog title={editType ? 'EDIT TYPE' : 'NEW TYPE'} onclose={() => (showTypeForm = false)}>
		<!-- svelte-ignore a11y_autofocus -->
		<div class="field-row">
			<label for="tf-name">NAME <span class="req">*</span></label><input
				id="tf-name"
				type="text"
				bind:value={fname}
				autofocus
			/>
		</div>
		{#if !editType}
			<div class="field-row">
				<label for="tf-slug">SLUG <span class="req">*</span></label><input
					id="tf-slug"
					type="text"
					bind:value={fslug}
					placeholder="e.g. gashapon"
				/>
			</div>
		{/if}
		<div class="field-row">
			<label for="tf-order">SORT ORDER</label><input
				id="tf-order"
				type="number"
				bind:value={forder}
			/>
		</div>
		{#snippet footer()}<div class="btn-row">
				<button class="btn btn--primary" onclick={saveType}>SAVE</button>
				<button class="btn" onclick={() => (showTypeForm = false)}>CANCEL</button>
			</div>{/snippet}
	</Dialog>
{/if}

{#if showFieldForm}
	<Dialog title={editField ? 'EDIT FIELD' : 'NEW FIELD'} onclose={() => (showFieldForm = false)}>
		{#if !editField}
			<!-- svelte-ignore a11y_autofocus -->
			<div class="field-row">
				<label for="ff-key">KEY <span class="req">*</span></label><input
					id="ff-key"
					type="text"
					bind:value={ffKey}
					autofocus
					placeholder="snake_case key"
				/>
			</div>
		{/if}
		<div class="field-row">
			<label for="ff-label">LABEL <span class="req">*</span></label><input
				id="ff-label"
				type="text"
				bind:value={ffLabel}
			/>
		</div>
		{#if !editField}
			<div class="field-row">
				<!-- svelte-ignore a11y_label_has_associated_control -->
				<label>FIELD TYPE</label>
				<DosSelect
					bind:value={ffType}
					options={fieldTypes.map((ft) => ({ value: ft, label: ft }))}
				/>
			</div>
		{/if}
		{#if ffType === 'select' || ffType === 'multi-select'}
			<div class="field-row" style="align-items:flex-start">
				<label for="ff-options"
					>OPTIONS<br /><span class="dim" style="font-size:0.75em">(one per line)</span
					></label
				>
				<textarea
					id="ff-options"
					bind:value={ffOptions}
					rows="5"
					placeholder="OPTION A&#10;OPTION B"
				></textarea>
			</div>
		{/if}
		<div class="field-row">
			<label for="ff-req">REQUIRED</label><input
				id="ff-req"
				type="checkbox"
				bind:checked={ffRequired}
			/>
		</div>
		<div class="field-row">
			<label for="ff-order">SORT ORDER</label><input
				id="ff-order"
				type="number"
				bind:value={ffOrder}
			/>
		</div>
		{#snippet footer()}<div class="btn-row">
				<button class="btn btn--primary" onclick={saveField}>SAVE</button>
				<button class="btn" onclick={() => (showFieldForm = false)}>CANCEL</button>
				{#if editField}<button
						class="btn btn--danger"
						onclick={() => {
							showFieldForm = false;
							delField = editField;
						}}>DELETE</button
					>{/if}
			</div>{/snippet}
	</Dialog>
{/if}

{#if delType}<Confirm
		message="Delete type '{delType.name}'?"
		onconfirm={doDeleteType}
		oncancel={() => (delType = null)}
	/>{/if}
{#if delField}<Confirm
		message="Delete field '{delField.label}'?"
		onconfirm={doDeleteField}
		oncancel={() => (delField = null)}
	/>{/if}
