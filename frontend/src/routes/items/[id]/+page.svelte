<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import QrDialog from '$lib/components/QrDialog.svelte';
	import { items as itemsApi, type Item, type HistoryEntry } from '$lib/api';
	import { setStatus } from '$lib/stores.svelte';
	import { condColor } from '$lib/utils';

	let item = $state<Item | null>(null);
	let loading = $state(true);
	let editing = $state(false);
	let deleting = $state(false);
	let uploading = $state(false);
	let showQr = $state(false);
	let fileInput: HTMLInputElement;
	let history = $state<HistoryEntry[]>([]);
	let historyLoading = $state(false);

	const id = $derived(page.params.id as string);

	async function load() {
		loading = true;
		try {
			item = await itemsApi.get(id);
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			goto('/items');
		} finally {
			loading = false;
		}
		loadHistory();
	}

	async function loadHistory() {
		historyLoading = true;
		try {
			history = (await itemsApi.history(id)).data;
		} catch (_) {
		} finally {
			historyLoading = false;
		}
	}

	async function moveImage(imgId: string, direction: -1 | 1) {
		if (!item) return;
		const imgs = [...item.images].sort((a, b) => a.sort_order - b.sort_order);
		const idx = imgs.findIndex((i) => i.id === imgId);
		const swapIdx = idx + direction;
		if (swapIdx < 0 || swapIdx >= imgs.length) return;
		// Swap sort_orders
		const order = imgs.map((img, i) => {
			if (i === idx) return { id: img.id, sort_order: imgs[swapIdx].sort_order };
			if (i === swapIdx) return { id: img.id, sort_order: imgs[idx].sort_order };
			return { id: img.id, sort_order: img.sort_order };
		});
		try {
			await itemsApi.reorderImages(item.id, order);
			item = await itemsApi.get(id);
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	async function doDelete() {
		try {
			await itemsApi.delete(id);
			setStatus(`Deleted: ${item!.name}`, 'ok');
			goto('/items');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			deleting = false;
		}
	}

	async function uploadPhoto(e: Event) {
		const file = (e.target as HTMLInputElement).files?.[0];
		if (!file || !item) return;
		uploading = true;
		try {
			await itemsApi.uploadImage(item.id, file);
			setStatus('Photo uploaded', 'ok');
			item = await itemsApi.get(id);
		} catch (err: unknown) {
			setStatus((err as Error).message, 'error');
		} finally {
			uploading = false;
		}
	}

	async function deleteImage(iid: string) {
		if (!item) return;
		try {
			await itemsApi.deleteImage(item.id, iid);
			item = await itemsApi.get(id);
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	async function setPrimary(iid: string) {
		if (!item) return;
		try {
			await itemsApi.setPrimary(item.id, iid);
			item = await itemsApi.get(id);
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	onMount(load);

	const fkeys = [
		{ n: 1, label: 'Back', action: () => goto('/items') },
		{ n: 2, label: 'Edit', action: () => (editing = true) },
		{ n: 3, label: 'Photo', action: () => fileInput?.click() },
		{
			n: 4,
			label: 'QR',
			action: () => {
				if (item) showQr = true;
			},
		},
		{ n: 7, label: 'Delete', action: () => (deleting = true) },
	];
</script>

<Shell {fkeys}>
	{#if loading}
		<div style="padding:2em; color:var(--fg-dim)">LOADING...</div>
	{:else if item}
		<div
			style="display:grid; grid-template-columns:1fr 28ch; gap:0; height:100%; overflow:hidden"
		>
			<!-- Main details -->
			<div style="overflow-y:auto; padding:0.5em 1ch">
				<Panel title="ITEM DETAIL — {item.name}">
					<div style="padding:0.5em 1ch">
						<table style="width:100%; border-collapse:collapse">
							<tbody>
								{#each [['NAME', item.name], ['TYPE', item.item_type.name], ['SERIES', item.series ?? '—'], ['CONDITION', item.condition], ['BOX', item.box_status], ['SOURCE', item.source ?? '—'], ['PRICE', item.price_jpy != null ? `¥${item.price_jpy.toLocaleString()}` : '—'], ['LOCATION', item.location ?? '—'], ['ACQUIRED', item.acquired_at?.slice(0, 10) ?? '—'], ['ASSET TAG', item.asset_tag ?? '—'], ['BARCODE', item.barcode ?? '—'], ['CREATED', item.created_at.slice(0, 10)], ['UPDATED', item.updated_at.slice(0, 10)]] as row}
									<tr style="border-bottom:1px solid var(--border2)">
										<td
											style="color:var(--accent); width:14ch; padding:2px 1ch; font-size:0.85em"
											>{row[0]}</td
										>
										<td
											class={row[0] === 'CONDITION'
												? condColor(item.condition)
												: 'bright'}
											style="padding:2px 1ch">{row[1]}</td
										>
									</tr>
								{/each}
							</tbody>
						</table>

						{#if item.notes}
							<div
								style="margin-top:0.5em; border-top:1px solid var(--border2); padding-top:0.5em"
							>
								<div class="accent" style="font-size:0.85em">NOTES</div>
								<div class="white" style="white-space:pre-wrap; margin-top:2px">
									{item.notes}
								</div>
							</div>
						{/if}

						{#if item.field_values.filter((f) => f.value).length > 0}
							<div
								style="margin-top:0.5em; border-top:1px solid var(--border2); padding-top:0.5em"
							>
								<div class="accent" style="font-size:0.85em; margin-bottom:4px">
									EXTENDED FIELDS
								</div>
								<table style="width:100%; border-collapse:collapse">
									<tbody>
										{#each item.field_values.filter((f) => f.value) as fv}
											<tr style="border-bottom:1px solid var(--border2)">
												<td
													style="color:var(--accent); width:18ch; padding:2px 1ch; font-size:0.85em"
													>{fv.label}</td
												>
												<td class="white" style="padding:2px 1ch"
													>{fv.value}</td
												>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						{/if}
					</div>
				</Panel>

				<!-- M4: History panel -->
				<Panel
					title="CHANGE HISTORY"
					meta={historyLoading ? '...' : String(history.length)}
				>
					<div style="padding:0.5em 1ch">
						{#if historyLoading}
							<div class="dim" style="font-size:0.85em">LOADING...</div>
						{:else if history.length === 0}
							<div class="dim" style="font-size:0.85em">NO CHANGES RECORDED</div>
						{:else}
							<table style="width:100%; border-collapse:collapse; font-size:0.8em">
								<thead>
									<tr style="border-bottom:1px solid var(--border)">
										<th
											style="text-align:left; color:var(--accent); padding:2px 1ch; width:12ch"
											>DATE</th
										>
										<th
											style="text-align:left; color:var(--accent); padding:2px 1ch; width:14ch"
											>FIELD</th
										>
										<th
											style="text-align:left; color:var(--fg-dim); padding:2px 1ch"
											>OLD</th
										>
										<th
											style="text-align:left; color:var(--fg-bright); padding:2px 1ch"
											>NEW</th
										>
									</tr>
								</thead>
								<tbody>
									{#each history as h}
										<tr style="border-bottom:1px solid var(--border2)">
											<td style="color:var(--fg-dim); padding:2px 1ch"
												>{h.changed_at.slice(0, 10)}</td
											>
											<td style="color:var(--accent); padding:2px 1ch"
												>{h.field.replace('ext:', '').toUpperCase()}</td
											>
											<td
												style="color:var(--fg-dim); padding:2px 1ch; max-width:20ch; overflow:hidden; text-overflow:ellipsis"
												>{h.old_value ?? '—'}</td
											>
											<td
												style="color:var(--fg-bright); padding:2px 1ch; max-width:20ch; overflow:hidden; text-overflow:ellipsis"
												>{h.new_value ?? '—'}</td
											>
										</tr>
									{/each}
								</tbody>
							</table>
						{/if}
					</div>
				</Panel>
			</div>

			<!-- Right sidebar: photos + QR -->
			<div
				style="border-left:1px solid var(--border); overflow-y:auto; display:flex; flex-direction:column"
			>
				<Panel title="PHOTOS" meta={String(item.images.length)}>
					<div style="padding:0.5em 1ch">
						{#if item.images.length === 0}
							<div
								class="dim"
								style="text-align:center; padding:1em; font-size:0.85em"
							>
								NO PHOTOS<br />[F3] TO UPLOAD
							</div>
						{/if}
						{#each item.images as img}
							<div
								style="margin-bottom:0.5em; border:1px solid var(--border); padding:2px"
							>
								<img
									src={img.thumb_url ?? img.url}
									alt={item.name}
									style="width:100%; display:block; image-rendering:pixelated"
								/>
								<div
									style="display:flex; gap:1ch; margin-top:2px; font-size:0.8em; flex-wrap:wrap"
								>
									{#if img.is_primary}
										<span class="ok">PRIMARY</span>
									{:else}
										<button
											class="btn"
											style="font-size:0.75em; padding:0 1ch"
											onclick={() => setPrimary(img.id)}>PRIMARY</button
										>
									{/if}
									<button
										class="btn"
										style="font-size:0.75em; padding:0 0.5ch"
										onclick={() => moveImage(img.id, -1)}>↑</button
									>
									<button
										class="btn"
										style="font-size:0.75em; padding:0 0.5ch"
										onclick={() => moveImage(img.id, 1)}>↓</button
									>
									<button
										class="btn btn--danger"
										style="font-size:0.75em; padding:0 1ch; margin-left:auto"
										onclick={() => deleteImage(img.id)}>DEL</button
									>
								</div>
							</div>
						{/each}
						<button
							class="btn full"
							onclick={() => fileInput?.click()}
							disabled={uploading}
							style="margin-top:0.5em; font-size:0.8em"
						>
							{uploading ? 'UPLOADING...' : '[F3] UPLOAD PHOTO'}
						</button>
					</div>
				</Panel>

				<Panel title="ASSET TAG">
					<div style="padding:0.5em 1ch; text-align:center">
						<div class="accent" style="letter-spacing:0.2em; margin-bottom:0.5em">
							{item.asset_tag}
						</div>
						<!-- svelte-ignore a11y_click_events_have_key_events -->
						<!-- svelte-ignore a11y_no_static_element_interactions -->
						<span
							style="color:var(--accent); font-size:0.8em; cursor:pointer"
							onclick={() => (showQr = true)}>[F4] VIEW QR CODE</span
						>
					</div>
				</Panel>
			</div>
		</div>
	{/if}
</Shell>

<!-- Hidden file input -->
<input
	bind:this={fileInput}
	type="file"
	accept="image/jpeg,image/png,image/webp"
	style="display:none"
	onchange={uploadPhoto}
/>

{#if showQr && item?.asset_tag}
	<QrDialog assetTag={item.asset_tag!} onclose={() => (showQr = false)} />
{/if}

{#if editing && item}
	<!-- Re-use ItemForm in edit mode -->
	{#await import('../ItemForm.svelte') then { default: ItemForm }}
		<ItemForm
			mode="edit"
			existingItem={item}
			oncancel={() => (editing = false)}
			onsave={async () => {
				editing = false;
				item = await itemsApi.get(id);
			}}
		/>
	{/await}
{/if}

{#if deleting}
	<Confirm
		message="DELETE '{item?.name.toUpperCase()}'? THIS CANNOT BE UNDONE."
		onconfirm={doDelete}
		oncancel={() => (deleting = false)}
	/>
{/if}
