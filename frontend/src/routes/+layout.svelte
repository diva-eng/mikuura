<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		auth,
		types as typesApi,
		locations as locsApi,
		setUnauthenticatedHandler,
	} from '$lib/api';
	import { appState } from '$lib/stores.svelte';

	let { children } = $props();
	let authError = $state(false);

	$effect(() => {
		if (appState.user) authError = false;
	});

	setUnauthenticatedHandler(() => {
		appState.user = null;
		authError = true;
	});

	onMount(async () => {
		if (page.url.pathname === '/login') return;
		try {
			appState.user = await auth.me();
			const [ts, ls] = await Promise.all([typesApi.list(), locsApi.list()]);
			appState.itemTypes = ts;
			appState.locations = ls;
		} catch {
			authError = true;
		}
	});
</script>

{@render children()}

{#if authError && page.url.pathname !== '/login'}
	<div class="dialog-backdrop" role="dialog" aria-modal="true">
		<div class="dialog" style="min-width:38ch; max-width:48ch">
			<div class="dialog__header">── ACCESS DENIED ──</div>
			<div class="dialog__body" style="padding:1em 1ch">
				<div
					class="err"
					style="border:1px solid var(--err); padding:0.4em 1ch; margin-bottom:0.75em; text-align:center; font-size:13px; letter-spacing:1px"
				>
					!! AUTHENTICATION REQUIRED !!
				</div>
				<p class="dim" style="font-size:13px; line-height:1.5">
					YOU ARE NOT LOGGED IN OR YOUR SESSION<br />
					HAS EXPIRED. PLEASE LOG IN TO CONTINUE.
				</p>
			</div>
			<div class="dialog__footer">
				<div class="btn-row">
					<!-- svelte-ignore a11y_autofocus -->
					<button class="btn btn--primary" autofocus onclick={() => goto('/login')}>
						[ENTER] GO TO LOGIN
					</button>
				</div>
			</div>
		</div>
	</div>
{/if}
