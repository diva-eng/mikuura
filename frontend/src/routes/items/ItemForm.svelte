<script lang="ts">
	import { untrack } from 'svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import DosDatePicker from '$lib/components/DosDatePicker.svelte';
	import { items as itemsApi, fields as fieldsApi, type Item, type Field } from '$lib/api';
	import { appState, setStatus } from '$lib/stores.svelte';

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

	let typeFields = $state<Field[]>([]);
	let extValues = $state<Record<string, string>>({});
	let saving = $state(false);
	let error = $state('');

	const conditions = ['MINT', 'GOOD', 'FAIR', 'JUNK'];
	const boxStatuses = ['UNKNOWN', 'WITH BOX', 'NO BOX', 'DAMAGED BOX'];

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
				field_values: fv,
			};

			if (mode === 'create') {
				await itemsApi.create(payload);
				setStatus(`Created: ${name}`, 'ok');
			} else {
				await itemsApi.update(existingItem!.id, payload);
				setStatus(`Saved: ${name}`, 'ok');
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

<Dialog title={mode === 'create' ? 'NEW ITEM' : 'EDIT ITEM'} onclose={oncancel}>
	<form onsubmit={submit} style="min-width:52ch">
		{#if error}
			<div class="err" style="margin-bottom:0.5em">{error}</div>
		{/if}

		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>NAME <span class="req">*</span></label>
			<!-- svelte-ignore a11y_autofocus -->
			<input type="text" bind:value={name} required autofocus />
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>TYPE <span class="req">*</span></label>
			<DosSelect
				bind:value={type_id}
				options={appState.itemTypes.map((t) => ({ value: t.id, label: t.name }))}
			/>
		</div>
		<div class="field-row">
			<label for="if-series">SERIES</label>
			<input id="if-series" type="text" bind:value={series} />
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>CONDITION <span class="req">*</span></label>
			<DosSelect
				bind:value={condition}
				options={conditions.map((c) => ({ value: c, label: c }))}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>BOX STATUS</label>
			<DosSelect
				bind:value={box_status}
				options={boxStatuses.map((b) => ({ value: b, label: b }))}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>LOCATION</label>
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
						{ value: '', label: '— unset —' },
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
			<label for="if-price">PRICE (JPY)</label>
			<input id="if-price" type="number" bind:value={price_jpy} min="0" />
		</div>
		<div class="field-row">
			<label for="if-source">SOURCE</label>
			<input id="if-source" type="text" bind:value={source} />
		</div>
		<div class="field-row">
			<label for="if-barcode">BARCODE</label>
			<input id="if-barcode" type="text" bind:value={barcode} />
		</div>
		<div class="field-row">
			<label for="if-acquired">ACQUIRED</label>
			<DosDatePicker bind:value={acquired_at} placeholder="── NONE ──" />
		</div>
		<div class="field-row" style="align-items:flex-start">
			<label for="if-notes" style="padding-top:2px">NOTES</label>
			<textarea id="if-notes" bind:value={notes} rows="3"></textarea>
		</div>

		<!-- Extended fields -->
		{#if typeFields.length > 0}
			<div style="border-top:1px solid var(--border); margin:0.5em 0; padding-top:0.5em">
				<div
					class="accent"
					style="font-size:0.8em; margin-bottom:4px; text-align:right; padding-right:1ch"
				>
					{appState.itemTypes.find((t) => t.id === type_id)?.name.toUpperCase()} FIELDS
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
				{saving ? 'SAVING...' : mode === 'create' ? 'CREATE [ENTER]' : 'SAVE [ENTER]'}
			</button>
			<button class="btn" onclick={oncancel}>CANCEL [ESC]</button>
		</div>
	{/snippet}
</Dialog>
