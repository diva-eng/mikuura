<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import {
		items as itemsApi,
		stats as statsApi,
		type Item,
		type ItemQuery,
		type Stats,
	} from '$lib/api';
	import { appState, setStatus, clearStatus } from '$lib/stores.svelte';
	import { registerKeys, inInput, PRI_PAGE } from '$lib/keyboard';
	import { typeColor, condColor, condCss, fmtPrice, fmtDate } from '$lib/utils';
	import { page } from '$app/stores';
	import ItemForm from './ItemForm.svelte';

	// ── State ────────────────────────────────────────────────────
	let data = $state<Item[]>([]);
	let total = $state(0);
	let totalPages = $state(1);
	let loading = $state(false);
	let cursor = $state(0);
	let statsData = $state<Stats | null>(null);
	let clockStr = $state('--:--:--');
	let blinkOn = $state(true);

	let query = $state<ItemQuery>({ page: 1, per_page: 50 });
	let searchInput = $state('');
	let filterType = $state('');
	let filterCond = $state('');
	let deleteTarget = $state<Item | null>(null);
	let showNewForm = $state(false);

	let searchEl: HTMLInputElement;
	let tbodyEl: HTMLElement;

	// ── Load ─────────────────────────────────────────────────────
	async function load() {
		loading = true;
		try {
			const res = await itemsApi.list(query);
			data = res.data;
			total = res.total;
			totalPages = res.total_pages;
			cursor = 0;
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		} finally {
			loading = false;
		}
	}

	async function loadStats() {
		try {
			statsData = await statsApi.get();
		} catch (_) {}
	}

	// M5: sync filter state to URL so it survives navigation / browser back
	function syncToUrl() {
		const params = new URLSearchParams();
		if (searchInput) params.set('search', searchInput);
		if (filterType) params.set('type_id', filterType);
		if (filterCond) params.set('condition', filterCond);
		if (query.page && query.page > 1) params.set('page', String(query.page));
		const qs = params.toString();
		goto(qs ? `/items?${qs}` : '/items', {
			replaceState: true,
			noScroll: true,
			keepFocus: true,
		});
	}

	function applySearch() {
		query = {
			...query,
			search: searchInput || undefined,
			type_id: filterType || undefined,
			condition: filterCond || undefined,
			page: 1,
		};
		syncToUrl();
	}

	function clearFilters() {
		searchInput = '';
		filterType = '';
		filterCond = '';
		query = { page: 1, per_page: 50 };
		syncToUrl();
	}

	function setTypeFilter(id: string) {
		filterType = filterType === id ? '' : id;
		query = { ...query, type_id: filterType || undefined, page: 1 };
		syncToUrl();
	}

	function setCondFilter(c: string) {
		filterCond = filterCond === c ? '' : c;
		query = { ...query, condition: filterCond || undefined, page: 1 };
		syncToUrl();
	}

	// ── Keyboard — registered in onMount, unregistered on destroy ────────────────

	async function confirmDelete() {
		if (!deleteTarget) return;
		try {
			await itemsApi.delete(deleteTarget.id);
			setStatus(`DELETED: ${deleteTarget.name}`, 'ok');
			deleteTarget = null;
			load();
			loadStats();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			deleteTarget = null;
		}
	}

	const selItem = $derived(data[cursor] ?? null);

	$effect(() => {
		query;
		load();
	});

	onMount(() => {
		clearStatus();
		// M5: seed filter state from URL params on initial load
		const urlParams = new URLSearchParams($page.url.search);
		if (urlParams.get('search')) searchInput = urlParams.get('search')!;
		if (urlParams.get('type_id')) filterType = urlParams.get('type_id')!;
		if (urlParams.get('condition')) filterCond = urlParams.get('condition')!;
		const urlPage = Number(urlParams.get('page'));
		query = {
			page: urlPage > 1 ? urlPage : 1,
			per_page: 50,
			search: searchInput || undefined,
			type_id: filterType || undefined,
			condition: filterCond || undefined,
		};
		loadStats();

		function tick() {
			const d = new Date();
			const h = String(d.getHours()).padStart(2, '0');
			const m = String(d.getMinutes()).padStart(2, '0');
			const s = String(d.getSeconds()).padStart(2, '0');
			clockStr = `${h}:${m}:${s}`;
			blinkOn = d.getSeconds() % 2 === 0;
		}
		tick();
		const clockId = setInterval(tick, 1000);

		const unregKeys = registerKeys((e) => {
			const inp = inInput(e);
			// Let inputs handle their own typing except for these passthrough keys
			if (inp && e.key !== 'Escape' && e.key !== 'Enter') return false;

			switch (e.key) {
				case 'ArrowDown':
					if (inp) return false;
					cursor = Math.min(cursor + 1, data.length - 1);
					tbodyEl?.querySelectorAll('tr')[cursor]?.scrollIntoView({ block: 'nearest' });
					return true;
				case 'ArrowUp':
					if (inp) return false;
					cursor = Math.max(cursor - 1, 0);
					tbodyEl?.querySelectorAll('tr')[cursor]?.scrollIntoView({ block: 'nearest' });
					return true;
				case 'Enter':
					if (!inp && data[cursor]) {
						goto(`/items/${data[cursor].id}`);
						return true;
					}
					return false;
				case 'Insert':
				case 'n':
				case 'N':
					if (!inp) {
						showNewForm = true;
						return true;
					}
					return false;
				case 'Delete':
					if (!inp && data[cursor]) {
						deleteTarget = data[cursor];
						return true;
					}
					return false;
				case '/':
					if (!inp) {
						searchEl?.focus();
						return true;
					}
					return false;
				case 'Escape':
					if (inp) {
						(e.target as HTMLElement).blur();
						return true;
					}
					clearFilters();
					return true;
				case 'PageDown':
					if (query.page! < totalPages) {
						query = { ...query, page: query.page! + 1 };
						return true;
					}
					return false;
				case 'PageUp':
					if (query.page! > 1) {
						query = { ...query, page: query.page! - 1 };
						return true;
					}
					return false;
			}
			return false;
		}, PRI_PAGE);

		return () => {
			clearInterval(clockId);
			unregKeys();
		};
	});

	// F4, F6, F7 are free — not used by any nav tab (F1 F2 F3 _ F5 _ _ F8 F9)
	const fkeys = [
		{ n: 4, label: 'NEW', action: () => showNewForm = true },
		{ n: 6, label: 'VIEW', action: () => selItem && goto(`/items/${selItem.id}`) },
		{
			n: 7,
			label: 'DELETE',
			action: () => {
				if (selItem) deleteTarget = selItem;
			},
		},
	];

	const hints = [
		{ key: '↑↓', label: 'NAV' },
		{ key: 'ENTER', label: 'OPEN' },
		{ key: 'N', label: 'NEW' },
		{ key: '/', label: 'SEARCH' },
		{ key: 'PgUpDn', label: 'PAGE' },
		{ key: 'DEL', label: 'DELETE' },
	];

	const conditions = ['MINT', 'GOOD', 'FAIR', 'JUNK'];
</script>

<Shell {fkeys} {hints}>
	<!-- ── Search bar ── -->
	<div class="searchbar">
		<span class="searchbar__prompt">SEARCH&gt;</span>
		<input
			bind:this={searchEl}
			bind:value={searchInput}
			placeholder="NAME, SERIES, NOTES..."
			onkeydown={(e) => {
				if (e.key === 'Enter') {
					e.preventDefault();
					applySearch();
				}
			}}
			style="flex:2; min-width:0"
		/>
		<DosSelect
			bind:value={filterType}
			options={[
				{ value: '', label: 'ALL TYPES' },
				...appState.itemTypes.map((t) => ({ value: t.id, label: t.name })),
			]}
			onchange={applySearch}
			style="width:16ch"
		/>
		<DosSelect
			bind:value={filterCond}
			options={[
				{ value: '', label: 'ALL COND' },
				...conditions.map((c) => ({ value: c, label: c })),
			]}
			onchange={applySearch}
			style="width:12ch"
		/>
		<span class="dim" style="font-size:12px; white-space:nowrap">[ESC]=CLEAR</span>
	</div>

	<!-- ── Body: table + sidebar ── -->
	<div style="flex:1; display:flex; overflow:hidden; min-height:0">
		<!-- Table column -->
		<div style="flex:1; display:flex; flex-direction:column; overflow:hidden; min-width:0">
			<Panel
				title="COLLECTION"
				meta={loading ? 'LOADING...' : `${total} ITEMS  PG ${query.page}/${totalPages}`}
			>
				<table class="dtable">
					<colgroup>
						<col style="width:3%" />
						<!-- # -->
						<col style="width:22%" />
						<!-- NAME -->
						<col style="width:13%" />
						<!-- TYPE -->
						<col style="width:5%" />
						<!-- CO. -->
						<col style="width:13%" />
						<!-- LOCATION -->
						<col style="width:11%" />
						<!-- PRICE -->
						<col style="width:10%" />
						<!-- ACQUIRED -->
						<col style="width:14%" />
						<!-- ASSET TAG -->
						<col style="width:9%" />
						<!-- SERIES -->
					</colgroup>
					<thead>
						<tr>
							<th>#</th>
							<th>NAME</th>
							<th>TYPE</th>
							<th>CO.</th>
							<th>LOCATION</th>
							<th>PRICE</th>
							<th>ACQUIRED</th>
							<th>ASSET TAG</th>
							<th>SERIES</th>
						</tr>
					</thead>
					<tbody bind:this={tbodyEl}>
						{#each data as item, i}
							<tr
								class={i === cursor ? 'selected' : ''}
								onclick={() => (cursor = i)}
								ondblclick={() => goto(`/items/${item.id}`)}
							>
								<td class="dim">{(query.page! - 1) * query.per_page! + i + 1}</td>
								<td class="bright truncate">{item.name.toUpperCase()}</td>
								<td class="truncate" style="color:{typeColor(item.item_type.name)}"
									>{item.item_type.name.toUpperCase()}</td
								>
								<td class={condColor(item.condition)}>{item.condition}</td>
								<td class="dim truncate">{item.location?.toUpperCase() ?? ''}</td>
								<td class="accent">{fmtPrice(item.price_jpy)}</td>
								<td class="dim">{fmtDate(item.acquired_at)}</td>
								<td class="dim" style="font-size:12px">{item.asset_tag ?? ''}</td>
								<td class="dim truncate">{item.series?.toUpperCase() ?? ''}</td>
							</tr>
						{/each}
						{#if !loading && data.length === 0}
							<tr>
								<td
									colspan="9"
									style="text-align:center; padding:2em; color:var(--fg-dim)"
								>
									── NO ITEMS FOUND. PRESS [N] OR [F2] TO ADD ONE. ──
								</td>
							</tr>
						{/if}
					</tbody>
				</table>
			</Panel>
		</div>

		<!-- ── Right sidebar ── -->
		<div class="sidebar">
			<!-- Quick filter by type -->
			<div class="sidebar-title">QUICK FILTER</div>
			<!-- svelte-ignore a11y_click_events_have_key_events -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="sidebar-item {!filterType ? 'active' : ''}"
				onclick={() => setTypeFilter('')}
			>
				<span>{!filterType ? '▶' : '  '} ALL ITEMS</span>
				<span class="sidebar-count">{statsData?.total_items ?? total}</span>
			</div>
			{#each appState.itemTypes as t}
				{@const stat = statsData?.items_by_type.find((s) => s.slug === t.slug)}
				{@const count = stat?.count ?? 0}
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					class="sidebar-item {filterType === t.id ? 'active' : ''}"
					onclick={() => setTypeFilter(t.id)}
				>
					<span
						style="padding-left:6px; color:{filterType === t.id
							? 'inherit'
							: typeColor(t.name)}"
						class={count === 0 ? 'dim' : ''}
						>{filterType === t.id ? '▶' : ' '} {t.name.toUpperCase()}</span
					>
					<span class="sidebar-count {count === 0 ? 'dim' : ''}">{count}</span>
				</div>
			{/each}

			<!-- Condition filter -->
			<div class="sidebar-title">CONDITION</div>
			<!-- svelte-ignore a11y_click_events_have_key_events -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="sidebar-item {!filterCond ? 'active' : ''}"
				onclick={() => setCondFilter('')}
			>
				<span>{!filterCond ? '▶' : '  '} ALL</span>
				<span class="sidebar-count">{statsData?.total_items ?? total}</span>
			</div>
			{#each conditions as c}
				{@const count =
					statsData?.items_by_condition.find((x) => x.condition === c)?.count ?? 0}
				<!-- svelte-ignore a11y_click_events_have_key_events -->
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					class="sidebar-item {filterCond === c ? 'active' : ''}"
					onclick={() => setCondFilter(c)}
				>
					<span style="padding-left:6px; color:{condCss(c)}"
						>{filterCond === c ? '▶' : ' '} {c}</span
					>
					<span class="sidebar-count">{count}</span>
				</div>
			{/each}

			<!-- Selected item preview -->
			<div class="sidebar-title">SELECTED</div>
			{#if selItem}
				<div style="font-size:13px; color:var(--fg-bright)">
					{selItem.asset_tag ?? selItem.id.slice(0, 8).toUpperCase()}
				</div>
				<div
					style="font-size:12px; color:var(--fg); word-break:break-word; line-height:1.3; margin-bottom:2px"
				>
					{selItem.name.substring(0, 26).toUpperCase()}{selItem.name.length > 26
						? '...'
						: ''}
				</div>
				<div style="font-size:12px; color:{condCss(selItem.condition)}">
					{selItem.condition}
				</div>
				{#if selItem.price_jpy != null}
					<div style="font-size:13px; color:var(--fg-bright)">
						{fmtPrice(selItem.price_jpy)}
					</div>
				{/if}
				{#if selItem.location}
					<div style="font-size:12px; color:var(--fg-dim)">
						{selItem.location.toUpperCase()}
					</div>
				{/if}
				<div style="display:flex; gap:8px; margin-top:4px">
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<!-- svelte-ignore a11y_no_static_element_interactions -->
					<span
						style="color:var(--accent); cursor:pointer; font-size:13px"
						onclick={() => goto(`/items/${selItem!.id}`)}>[VIEW]</span
					>
					<!-- svelte-ignore a11y_click_events_have_key_events -->
					<!-- svelte-ignore a11y_no_static_element_interactions -->
					<span
						style="color:var(--err); cursor:pointer; font-size:13px"
						onclick={() => {
							deleteTarget = selItem;
						}}>[DEL]</span
					>
				</div>
			{:else}
				<div style="font-size:12px; color:var(--fg-dim)">── NONE ──</div>
			{/if}

			<div style="flex:1"></div>

			<!-- Clock + sys info -->
			<div style="border-top:1px solid var(--border2); padding-top:4px; text-align:center">
				<div style="font-size:11px; color:var(--accent2); letter-spacing:1px">
					MIKUURA CMS v0.1
				</div>
				<div
					style="font-size:18px; color:var(--accent); margin-top:2px; letter-spacing:2px"
				>
					{clockStr}
				</div>
				<div style="font-size:11px; color:var(--fg-dim)">
					{blinkOn ? '█' : '░'} SYS ONLINE
				</div>
			</div>
		</div>
	</div>
</Shell>

{#if showNewForm}
	<ItemForm
		mode="create"
		oncancel={() => (showNewForm = false)}
		onsave={() => { showNewForm = false; load(); }}
	/>
{/if}

{#if deleteTarget}
	<Confirm
		message="DELETE '{deleteTarget.name.toUpperCase()}'? THIS CANNOT BE UNDONE."
		onconfirm={confirmDelete}
		oncancel={() => (deleteTarget = null)}
	/>
{/if}
