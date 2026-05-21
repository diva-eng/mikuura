<script lang="ts">
	import { goto } from '$app/navigation';
	import { auth } from '$lib/api';
	import { appState } from '$lib/stores.svelte';
	import '../../app.css';

	let username = $state('');
	let password = $state('');
	let error = $state('');
	let loading = $state(false);

	async function submit(e?: SubmitEvent) {
		e?.preventDefault();
		error = '';
		loading = true;
		try {
			await auth.login(username, password);
			appState.user = await auth.me();
			goto('/items');
		} catch (err: unknown) {
			error = (err as Error).message ?? 'Login failed';
		} finally {
			loading = false;
		}
	}
</script>

<div id="app">
	<div class="titlebar">
		<span class="titlebar__left"></span>
		<span class="titlebar__title">MIKUURA // COLLECTION MANAGEMENT SYSTEM</span>
		<span class="titlebar__right">
			<button class="winbtn" tabindex="-1">_</button>
			<button class="winbtn" tabindex="-1">□</button>
			<button class="winbtn" tabindex="-1">✕</button>
		</span>
	</div>

	<div class="infobar">
		{#if error}
			<span class="infobar__msg--error">{error}</span>
		{:else}
			<span style="opacity:0.6">AWAITING AUTHENTICATION ■</span>
		{/if}
	</div>

	<div class="main" style="display:flex; align-items:center; justify-content:center;">
		<div class="dialog" style="min-width:48ch; max-width:60ch">
			<div class="dialog__header">─── LOGIN ───</div>
			<form class="dialog__body" onsubmit={submit}>
				<pre
					class="dim"
					style="margin-bottom:1em; font-size:12px; line-height:1.2; text-align:center; overflow:hidden">__  __ ___ _  ___   _ _   _ ____    _
|  \/  |_ _| |/ / | | | | | |  _ \  / \
| |\/| || || ' /| | | | | | | |_) |/ _ \
| |  | || || . \| |_| | |_| |  _ &lt;/ ___ \
|_|  |_|___|_|\_\___/ \___/|_| \_/_/   \_\</pre>

				<div class="field-row">
					<label for="u">USERNAME</label>
					<input id="u" type="text" bind:value={username} autocomplete="username" />
				</div>
				<div class="field-row">
					<label for="p">PASSWORD</label>
					<input
						id="p"
						type="password"
						bind:value={password}
						autocomplete="current-password"
					/>
				</div>
				<div class="btn-row" style="justify-content:flex-start; margin-top:0.5em">
					<button type="submit" class="btn btn--primary" disabled={loading}>
						{loading ? 'AUTHENTICATING...' : '[ENTER] LOGIN'}
					</button>
				</div>
			</form>
		</div>
	</div>

	<div class="fkeybar">
		<div class="fkey fkey--disabled">
			<span class="fkey__num">F1</span><span class="fkey__label">Help</span>
		</div>
		<div style="flex:1"></div>
		<div class="fkey fkey--disabled">
			<span class="fkey__num">F10</span><span class="fkey__label">Quit</span>
		</div>
	</div>
</div>
