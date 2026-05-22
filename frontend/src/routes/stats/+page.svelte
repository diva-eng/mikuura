<script lang="ts">
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import { stats as statsApi, type Stats } from '$lib/api';
	import { setStatus } from '$lib/stores.svelte';
	import { typeColor, condCss } from '$lib/utils';
	import { t } from '$lib/i18n';

	let data = $state<Stats | null>(null);

	const maxC = $derived(data ? Math.max(...data.items_by_condition.map((x) => x.count), 1) : 1);
	const maxT = $derived(data ? Math.max(...data.items_by_type.map((x) => x.count), 1) : 1);

	onMount(async () => {
		try {
			data = await statsApi.get();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	});

	// F5 is the STATS nav tab — use F4 for page action
	const fkeys = $derived([
		{
			n: 4,
			label: t('stats.fkey_refresh'),
			action: async () => {
				data = await statsApi.get();
			},
		},
	]);
</script>

<Shell {fkeys}>
	<div style="overflow-y:auto; padding:0.5em 1ch; height:100%">
		{#if !data}
			<div class="dim">{t('items.loading')}</div>
		{:else}
			<div style="display:grid; grid-template-columns:1fr 1fr; gap:1ch">
				<!-- Summary -->
				<Panel title={t('stats.summary')}>
					<div style="padding:0.5em 1ch">
						<table style="border-collapse:collapse; width:100%">
							<tbody>
								<tr
									><td class="accent" style="padding:2px 1ch; width:22ch"
										>{t('stats.meta_total_items')}</td
									>
									<td class="bright">{data.total_items}</td></tr
								>
								<tr
									><td class="accent" style="padding:2px 1ch">{t('stats.meta_total_value')}</td>
									<td class="bright">¥{data.total_value_jpy.toLocaleString()}</td
									></tr
								>
								<tr
									><td class="accent" style="padding:2px 1ch">{t('stats.meta_no_loc')}</td>
									<td class={data.items_no_location > 0 ? 'warn' : 'dim'}
										>{data.items_no_location}</td
									></tr
								>
								<tr
									><td class="accent" style="padding:2px 1ch">{t('stats.meta_no_photo')}</td>
									<td class={data.items_no_photo > 0 ? 'warn' : 'dim'}
										>{data.items_no_photo}</td
									></tr
								>
							</tbody>
						</table>
					</div>
				</Panel>

				<!-- By condition -->
				<Panel title={t('stats.by_cond')}>
					<div style="padding:0.5em 1ch">
						{#each data.items_by_condition as c}
							{@const pct = maxC === 0 ? 0 : Math.round((c.count / maxC) * 100)}
							<div
								style="display:flex; align-items:center; gap:6px; margin-bottom:6px; font-size:15px"
							>
								<span style="width:5ch; flex-shrink:0; color:{condCss(c.condition)}"
									>{c.condition}</span
								>
								<div
									style="flex:1; display:flex; overflow:hidden; height:1.1em; align-items:center; min-width:0"
								>
									<span
										style="width:{pct}%; overflow:hidden; white-space:nowrap; color:{condCss(
											c.condition
										)}; line-height:1; letter-spacing:0">{'█'.repeat(60)}</span
									>
									<span
										style="flex:1; overflow:hidden; white-space:nowrap; color:var(--fg-dim); opacity:0.25; line-height:1; letter-spacing:0"
										>{'░'.repeat(60)}</span
									>
								</div>
								<span
									class="bright"
									style="width:3ch; text-align:right; flex-shrink:0"
									>{c.count}</span
								>
							</div>
						{/each}
					</div>
				</Panel>

				<!-- By type -->
				<Panel title={t('stats.by_type')} meta={t('stats.col_all_types')}>
					<div style="padding:0.5em 1ch">
						<table class="dtable">
							<colgroup>
								<col />
								<col style="width:8ch" />
								<col style="width:14ch" />
							</colgroup>
							<thead>
								<tr>
									<th>{t('stats.col_type')}</th>
									<th style="text-align:right">{t('stats.col_count')}</th>
									<th style="text-align:right">{t('stats.col_value')}</th>
								</tr>
							</thead>
							<tbody>
								{#each data.items_by_type.filter((row) => row.count > 0) as row}
									<tr>
										<td style="color:{typeColor(row.type_name)}"
											>{row.type_name.toUpperCase()}</td
										>
										<td class="bright" style="text-align:right">{row.count}</td>
										<td class="accent" style="text-align:right"
											>{row.value_jpy > 0
												? '¥' + row.value_jpy.toLocaleString()
												: '—'}</td
										>
									</tr>
								{/each}
								{#if data.items_by_type.filter((row) => row.count > 0).length === 0}
									<tr
										><td
											colspan="3"
											class="dim"
											style="text-align:center; padding:1em">{t('stats.empty')}</td
										></tr
									>
								{/if}
							</tbody>
						</table>
					</div>
				</Panel>

				<!-- Bar chart by type -->
				<Panel title={t('stats.distribution')}>
					<div style="padding:0.5em 1ch">
						{#each data.items_by_type.filter((row) => row.count > 0) as row}
							{@const pct = maxT === 0 ? 0 : Math.round((row.count / maxT) * 100)}
							<div style="margin-bottom:7px">
								<div
									style="color:{typeColor(
										row.type_name
									)}; font-size:15px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis"
								>
									{row.type_name.toUpperCase()}
								</div>
								<div
									style="display:flex; align-items:center; gap:4px; font-size:15px"
								>
									<div
										style="flex:1; display:flex; overflow:hidden; height:1.1em; align-items:center; min-width:0"
									>
										<span
											style="width:{pct}%; overflow:hidden; white-space:nowrap; color:{typeColor(
												row.type_name
											)}; line-height:1; letter-spacing:0"
											>{'█'.repeat(60)}</span
										>
										<span
											style="flex:1; overflow:hidden; white-space:nowrap; color:var(--fg-dim); opacity:0.25; line-height:1; letter-spacing:0"
											>{'░'.repeat(60)}</span
										>
									</div>
									<span
										class="bright"
										style="width:3ch; text-align:right; flex-shrink:0"
										>{row.count}</span
									>
								</div>
							</div>
						{/each}
					</div>
				</Panel>

				<!-- L7: By location -->
				<Panel title={t('stats.by_loc')} meta={t('stats.col_top_locs')}>
					<div style="padding:0.5em 1ch">
						<table class="dtable">
							<thead>
								<tr>
									<th>{t('stats.col_location')}</th>
									<th style="text-align:right; width:60px">{t('stats.col_count')}</th>
									<th style="text-align:right; width:110px">{t('stats.col_value')}</th>
								</tr>
							</thead>
							<tbody>
								{#each data.items_by_location as loc}
									<tr>
										<td class="accent">{loc.location_name.toUpperCase()}</td>
										<td class="bright" style="text-align:right">{loc.count}</td>
										<td class="accent" style="text-align:right"
											>{loc.value_jpy > 0
												? '¥' + loc.value_jpy.toLocaleString()
												: '—'}</td
										>
									</tr>
								{/each}
								{#if data.items_by_location.length === 0}
									<tr
										><td
											colspan="3"
											class="dim"
											style="text-align:center; padding:1em">{t('stats.no_data')}</td
										></tr
									>
								{/if}
							</tbody>
						</table>
					</div>
				</Panel>

				<!-- L8: Acquisitions by month -->
				{#if data.acquisitions_by_month.length > 0}
					{@const maxMonth = Math.max(
						...data.acquisitions_by_month.map((m) => m.count),
						1
					)}
					<Panel title={t('stats.by_month')} meta={t('stats.col_last_24')}>
						<div style="padding:0.5em 1ch">
							{#each data.acquisitions_by_month as m}
								{@const pct = Math.round((m.count / maxMonth) * 100)}
								<div
									style="display:flex; align-items:center; gap:6px; margin-bottom:4px; font-size:13px"
								>
									<span style="width:8ch; flex-shrink:0; color:var(--accent)"
										>{m.month}</span
									>
									<div
										style="flex:1; display:flex; overflow:hidden; height:1em; align-items:center; min-width:0"
									>
										<span
											style="width:{pct}%; overflow:hidden; white-space:nowrap; color:var(--ok); line-height:1; letter-spacing:0"
											>{'█'.repeat(60)}</span
										>
										<span
											style="flex:1; overflow:hidden; white-space:nowrap; color:var(--fg-dim); opacity:0.2; line-height:1; letter-spacing:0"
											>{'░'.repeat(60)}</span
										>
									</div>
									<span
										class="bright"
										style="width:3ch; text-align:right; flex-shrink:0"
										>{m.count}</span
									>
								</div>
							{/each}
						</div>
					</Panel>
				{/if}
			</div>
		{/if}
	</div>
</Shell>
