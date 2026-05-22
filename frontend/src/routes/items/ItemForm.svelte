<script lang="ts">
	import { untrack } from 'svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import DosDatePicker from '$lib/components/DosDatePicker.svelte';
	import { items as itemsApi, fields as fieldsApi, type Item, type Field } from '$lib/api';
	import { appState, setStatus } from '$lib/stores.svelte';
	import { t } from '$lib/i18n';
	import ScannerDialog from '$lib/components/ScannerDialog.svelte';

	let {
		mode,
		existingItem = null,
		oncancel,
		onsave,
	}: {
		mode: 'create' | 'edit';
		existingItem?: Item | null;
		oncancel: () => void;
		onsave: () => void;
	} = $props();

	// ── Form state ────────────────────────────────────────────────
	let name = $state(untrack(() => existingItem?.name ?? ''));
	let type_id = $state(untrack(() => existingItem?.type_id ?? appState.itemTypes[0]?.id ?? ''));
	let series = $state(untrack(() => existingItem?.series ?? ''));
	let condition = $state(untrack(() => existingItem?.condition ?? 'GOOD'));
	let box_status = $state(untrack(() => existingItem?.box_status ?? 'UNKNOWN'));
	let source = $state(untrack(() => existingItem?.source ?? ''));
	let price_jpy = $state<string>(untrack(() => existingItem?.price_jpy?.toString() ?? ''));
	let location_id = $state(untrack(() => existingItem?.location_id ?? ''));
	let notes = $state(untrack(() => existingItem?.notes ?? ''));
	let barcode = $state(untrack(() => existingItem?.barcode ?? ''));
	let acquired_at = $state(untrack(() => existingItem?.acquired_at?.slice(0, 10) ?? ''));
	let assetTag = $state('');
	let showAssetScanner = $state(false);
	let showBarcodeScanner = $state(false);

	let typeFields = $state<Field[]>([]);
	let extValues = $state<Record<string, string>>({});
	let saving = $state(false);
	let error = $state('');

	const conditions = ['MINT', 'GOOD', 'FAIR', 'JUNK'];
	const boxStatuses = ['UNKNOWN', 'WITH BOX', 'NO BOX', 'DAMAGED BOX'];
	const condLabels = $derived(['MINT', 'GOOD', 'FAIR', 'JUNK'].map((c) => ({ value: c, label: t(`cond.${c.toLowerCase()}`) })));
	const boxLabels = $derived([
		{ value: 'UNKNOWN', label: t('box.unknown') },
		{ value: 'WITH BOX', label: t('box.with') },
		{ value: 'NO BOX', label: t('box.without') },
		{ value: 'DAMAGED BOX', label: t('box.damaged') },
	]);

	// Load extended fields when type changes
	$effect(() => {
		if (!type_id) return;
		fieldsApi.list(type_id).then((fs) => {
			typeFields = fs;
			// Seed existing values
			if (existingItem) {
				const seed: Record<string, string> = {};
				for (const fv of existingItem.field_values) seed[fv.key] = fv.value ?? '';
				extValues = seed;
			}
		});
	});

	async function submit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		try {
			// Validate required extended fields
			for (const f of typeFields) {
				if (f.required && f.field_type !== 'bool') {
					const val = (extValues[f.key] ?? '').trim();
					if (!val) {
						error = `"${f.label}" is required`;
						saving = false;
						return;
					}
				}
			}

			const fv: Record<string, string | null> = {};
			for (const f of typeFields) fv[f.key] = extValues[f.key] ?? null;

			const payload = {
				name,
				type_id,
				series: series || undefined,
				condition,
				box_status,
				source: source || undefined,
				price_jpy: price_jpy ? parseInt(price_jpy) : undefined,
				location_id: location_id || undefined,
				notes: notes || undefined,
				barcode: barcode || undefined,
				acquired_at: acquired_at || undefined,
				asset_tag: mode === 'create' ? (assetTag.trim() || undefined) : undefined,
				field_values: fv,
			};

			if (mode === 'create') {
				await itemsApi.create(payload);
				setStatus(t('status.item_created', { name }), 'ok');
			} else {
				await itemsApi.update(existingItem!.id, payload);
				setStatus(t('status.item_saved', { name }), 'ok');
			}
			onsave();
		} catch (e: unknown) {
			error = (e as Error).message;
		} finally {
			saving = false;
		}
	}

	function fieldInput(f: Field): string {
		if (f.field_type === 'bool') return 'checkbox';
		if (f.field_type === 'number') return 'number';
		if (f.field_type === 'date') return 'date';
		if (f.field_type === 'url') return 'url';
		return 'text';
	}

	function parseOptions(f: Field): string[] {
		try {
			return f.options ? JSON.parse(f.options) : [];
		} catch {
			return [];
		}
	}
</script>

<Dialog title={mode === 'create' ? t('form.title_new') : t('form.title_edit')} onclose={oncancel}>
	<form onsubmit={submit} style="min-width:52ch">
		{#if error}
			<div class="err" style="margin-bottom:0.5em">{error}</div>
		{/if}

		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('form.field_name')} <span class="req">*</span></label>
			<!-- svelte-ignore a11y_autofocus -->
			<input type="text" bind:value={name} required autofocus />
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('form.field_type')} <span class="req">*</span></label>
			<DosSelect
				bind:value={type_id}
				options={appState.itemTypes.map((itype) => ({ value: itype.id, label: itype.name }))}
			/>
		</div>
		<div class="field-row">
			<label for="if-series">{t('form.field_series')}</label>
			<input id="if-series" type="text" bind:value={series} />
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('form.field_condition')} <span class="req">*</span></label>
			<DosSelect
				bind:value={condition}
				options={condLabels}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('form.field_box')}</label>
			<DosSelect
				bind:value={box_status}
				options={boxLabels}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('form.field_location')}</label>
			<DosSelect
				bind:value={location_id}
				options={(() => {
					// M10: indent children by depth using parent_id chain
					const locMap = new Map(appState.locations.map((l) => [l.id, l]));
					function depth(id: string): number {
						let d = 0,
							cur = locMap.get(id);
						while (cur?.parent_id) {
							d++;
							cur = locMap.get(cur.parent_id);
						}
						return d;
					}
					return [
						{ value: '', label: t('form.loc_unset') },
						...appState.locations.map((l) => ({
							value: l.id,
							label:
								'  '.repeat(depth(l.id)) +
								(l.code ? `${l.code}  ${l.name}` : l.name),
						})),
					];
				})()}
			/>
		</div>
		<div class="field-row">
			<label for="if-price">{t('form.field_price')}</label>
			<input id="if-price" type="number" bind:value={price_jpy} min="0" />
		</div>
		<div class="field-row">
			<label for="if-source">{t('form.field_source')}</label>
			<input id="if-source" type="text" bind:value={source} />
		</div>
		{#if mode === 'create'}
			<div class="field-row">
				<label for="if-asset-tag">{t('form.field_asset_tag')}</label>
				<div style="display:flex; gap:4px">
					<input
						id="if-asset-tag"
						type="text"
						bind:value={assetTag}
						placeholder={t('form.asset_tag_ph')}
						style="flex:1; min-width:0"
					/>
					<button
						type="button"
						class="btn"
						style="flex-shrink:0"
						onclick={() => (showAssetScanner = true)}
					>
						{t('form.scan')}
					</button>
				</div>
			</div>
		{/if}
		<div class="field-row">
			<label for="if-barcode">{t('form.field_barcode')}</label>
			<div style="display:flex; gap:4px">
				<input id="if-barcode" type="text" bind:value={barcode} style="flex:1; min-width:0" />
				<button
					type="button"
					class="btn"
					style="flex-shrink:0"
					onclick={() => (showBarcodeScanner = true)}
				>
					{t('form.scan')}
				</button>
			</div>
		</div>
		<div class="field-row">
			<label for="if-acquired">{t('form.field_acquired')}</label>
			<DosDatePicker bind:value={acquired_at} />
		</div>
		<div class="field-row" style="align-items:flex-start">
			<label for="if-notes" style="padding-top:2px">{t('form.field_notes')}</label>
			<textarea id="if-notes" bind:value={notes} rows="3"></textarea>
		</div>

		<!-- Extended fields -->
		{#if typeFields.length > 0}
			<div style="border-top:1px solid var(--border); margin:0.5em 0; padding-top:0.5em">
				<div
					class="accent"
					style="font-size:0.8em; margin-bottom:4px; text-align:right; padding-right:1ch"
				>
					{t('form.ext_header', { type: appState.itemTypes.find((itype) => itype.id === type_id)?.name.toUpperCase() ?? '' })}
				</div>
				{#each typeFields as f}
					<div class="field-row">
						<!-- svelte-ignore a11y_label_has_associated_control -->
						<label
							>{f.label.toUpperCase()}{#if f.required}<span class="req">
									*</span
								>{/if}</label
						>
						{#if f.field_type === 'select'}
							<DosSelect
								bind:value={extValues[f.key]}
								options={[
									{ value: '', label: '—' },
									...parseOptions(f).map((opt) => ({ value: opt, label: opt })),
								]}
							/>
						{:else if f.field_type === 'multi-select'}
							<!-- Multi-select: comma-separated values stored as text -->
							<div style="display:flex; flex-direction:column; gap:2px">
								{#each parseOptions(f) as opt}
									{@const vals = (extValues[f.key] ?? '')
										.split(',')
										.map((s) => s.trim())
										.filter(Boolean)}
									<label
										style="display:flex; align-items:center; gap:0.5ch; cursor:pointer"
									>
										<input
											type="checkbox"
											checked={vals.includes(opt)}
											onchange={(e) => {
												const cur = (extValues[f.key] ?? '')
													.split(',')
													.map((s) => s.trim())
													.filter(Boolean);
												if ((e.target as HTMLInputElement).checked)
													cur.push(opt);
												else {
													const i = cur.indexOf(opt);
													if (i >= 0) cur.splice(i, 1);
												}
												extValues[f.key] = cur.join(', ');
											}}
										/>{opt}
									</label>
								{/each}
							</div>
						{:else if f.field_type === 'bool'}
							<input
								type="checkbox"
								bind:checked={
									() => extValues[f.key] === 'true',
									(v) => (extValues[f.key] = v ? 'true' : 'false')
								}
							/>
						{:else if f.field_type === 'textarea'}
							<textarea bind:value={extValues[f.key]} rows="2"></textarea>
						{:else if f.field_type === 'color'}
							<input
								type="color"
								bind:value={extValues[f.key]}
								style="width:4ch; height:2em; padding:1px; border:1px solid var(--border); background:var(--bg)"
							/>
						{:else}
							<input type={fieldInput(f)} bind:value={extValues[f.key]} />
						{/if}
					</div>
				{/each}
			</div>
		{/if}
	</form>

	{#snippet footer()}
		<div class="btn-row">
			<button class="btn btn--primary" onclick={submit} disabled={saving}>
				{saving ? t('action.saving') : mode === 'create' ? t('form.submit_create') : t('form.submit_save')}
			</button>
			<button class="btn" onclick={oncancel}>{t('form.cancel')}</button>
		</div>
	{/snippet}
</Dialog>

{#if showAssetScanner}
	<ScannerDialog
		onscanned={(code) => {
			assetTag = code;
			showAssetScanner = false;
		}}
		onclose={() => (showAssetScanner = false)}
	/>
{/if}
{#if showBarcodeScanner}
	<ScannerDialog
		onscanned={(code) => {
			barcode = code;
			showBarcodeScanner = false;
		}}
		onclose={() => (showBarcodeScanner = false)}
	/>
{/if}
