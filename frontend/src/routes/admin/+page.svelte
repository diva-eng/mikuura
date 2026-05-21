<script lang="ts">
	import { onMount } from 'svelte';
	import Shell from '$lib/components/Shell.svelte';
	import Panel from '$lib/components/Panel.svelte';
	import Dialog from '$lib/components/Dialog.svelte';
	import Confirm from '$lib/components/Confirm.svelte';
	import DosSelect from '$lib/components/DosSelect.svelte';
	import { auth, users as usersApi, type User } from '$lib/api';
	import { appState, setStatus } from '$lib/stores.svelte';
	import { goto } from '$app/navigation';

	// ── Change password form ────────────────────────────────────────
	let curPw = $state('');
	let newPw = $state('');
	let confPw = $state('');
	let saving = $state(false);

	async function changePassword() {
		if (!curPw || !newPw || !confPw) {
			setStatus('All password fields are required', 'error');
			return;
		}
		if (newPw !== confPw) {
			setStatus('New passwords do not match', 'error');
			return;
		}
		if (newPw.length < 8) {
			setStatus('New password must be at least 8 characters', 'error');
			return;
		}
		saving = true;
		try {
			await auth.changePassword(curPw, newPw);
			curPw = '';
			newPw = '';
			confPw = '';
			// Re-fetch me to clear the default-pw warning if it was set
			appState.user = await auth.me();
			setStatus('Password changed successfully', 'ok');
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		} finally {
			saving = false;
		}
	}

	// ── User management (admin only) ────────────────────────────────
	const isAdmin = $derived(appState.user?.role === 'admin');
	const warnDefaultPw = $derived(appState.user?.warn_default_password === true);

	let allUsers = $state<User[]>([]);

	async function loadUsers() {
		if (!isAdmin) return;
		try {
			allUsers = await usersApi.list();
		} catch (_) {}
	}

	// New / edit user form
	let showUserForm = $state(false);
	let editUser = $state<User | null>(null);
	let delUser = $state<User | null>(null);
	let fuName = $state('');
	let fuPw = $state('');
	let fuRole = $state('user');

	const roleOptions = [
		{ value: 'user', label: 'USER' },
		{ value: 'admin', label: 'ADMIN' },
	];

	function openNewUser() {
		editUser = null;
		fuName = '';
		fuPw = '';
		fuRole = 'user';
		showUserForm = true;
	}

	function openEditUser(u: User) {
		editUser = u;
		fuName = u.username;
		fuPw = '';
		fuRole = u.role;
		showUserForm = true;
	}

	async function saveUser() {
		try {
			if (editUser) {
				const body: { username?: string; password?: string; role?: string } = {};
				if (fuName !== editUser.username) body.username = fuName;
				if (fuPw) body.password = fuPw;
				if (fuRole !== editUser.role) body.role = fuRole;
				await usersApi.update(editUser.id, body);
				setStatus('User updated', 'ok');
			} else {
				if (!fuPw) {
					setStatus('Password is required for new users', 'error');
					return;
				}
				await usersApi.create({ username: fuName, password: fuPw, role: fuRole as 'admin' | 'user' });
				setStatus('User created', 'ok');
			}
			showUserForm = false;
			loadUsers();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
		}
	}

	async function doDeleteUser() {
		if (!delUser) return;
		try {
			await usersApi.delete(delUser.id);
			setStatus('User deleted', 'ok');
			delUser = null;
			loadUsers();
		} catch (e: unknown) {
			setStatus((e as Error).message, 'error');
			delUser = null;
		}
	}

	onMount(async () => {
		if (appState.user && appState.user.role !== 'admin') {
			goto('/items');
			return;
		}
		// Re-fetch /me on every visit to the admin page so warn_default_password is always fresh
		try {
			appState.user = await auth.me();
		} catch (_) {}
		loadUsers();
	});

	const fkeys = $derived([
		{ n: 4, label: 'SAVE PW', action: changePassword },
		...(isAdmin ? [{ n: 6, label: 'NEW USER', action: openNewUser }] : []),
	]);
</script>

<Shell {fkeys}>
	<div style="padding:0.5em 1ch; overflow-y:auto; height:100%; display:flex; flex-direction:column; gap:0.5em">

		<!-- ── Default password warning ────────────────────────────── -->
		{#if warnDefaultPw}
			<div style="
				border: 1px solid var(--warn, #ff0);
				background: rgba(255,200,0,0.08);
				padding: 0.5em 1ch;
				display: flex;
				align-items: center;
				gap: 1ch;
				font-size: 0.88em;
				letter-spacing: 1px;
			">
				<span style="color:var(--warn,#ff0); font-size:1.1em">⚠</span>
				<span style="color:var(--warn,#ff0)">
					WARNING: ADMIN PASSWORD IS STILL THE DEFAULT <strong>"CHANGEME"</strong>.
					CHANGE IT BELOW BEFORE DEPLOYING.
				</span>
			</div>
		{/if}

		<!-- ── Account info ─────────────────────────────────────────── -->
		<Panel title="ACCOUNT">
			<div style="padding:0.5em 1ch">
				<table style="border-collapse:collapse; width:100%">
					<tbody>
						<tr>
							<td class="accent" style="padding:3px 1ch; width:16ch">USERNAME</td>
							<td class="bright">{appState.user?.username.toUpperCase() ?? '—'}</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">ROLE</td>
							<td class={appState.user?.role === 'admin' ? 'accent' : 'dim'}>
								{appState.user?.role?.toUpperCase() ?? '—'}
							</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">USER ID</td>
							<td class="dim" style="font-size:0.85em">{appState.user?.user_id ?? '—'}</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">AUTH TYPE</td>
							<td class="dim">BROWSER SESSION (JWT)</td>
						</tr>
					</tbody>
				</table>
			</div>
		</Panel>

		<!-- ── User management (admin only) ─────────────────────────── -->
		{#if isAdmin}
			<Panel title="USER MANAGEMENT" meta="{allUsers.length} USERS">
				<table class="dtable">
					<colgroup>
						<col style="width:22ch" />
						<col style="width:8ch" />
						<col />
						<col style="width:14ch" />
					</colgroup>
					<thead>
						<tr>
							<th>USERNAME</th>
							<th>ROLE</th>
							<th>CREATED</th>
							<th>ACTIONS</th>
						</tr>
					</thead>
					<tbody>
						{#each allUsers as u}
							<tr>
								<td class="bright">
									{u.username}
									{#if u.id === appState.user?.user_id}
										<span class="dim" style="font-size:0.8em"> (YOU)</span>
									{/if}
								</td>
								<td>
									<span class={u.role === 'admin' ? 'accent' : 'dim'}>
										{u.role.toUpperCase()}
									</span>
								</td>
								<td class="dim" style="font-size:0.85em">{u.created_at.slice(0, 10)}</td>
								<td style="white-space:nowrap">
									<button
										class="btn"
										style="padding:0 0.6ch; font-size:0.8em; margin-right:2px"
										onclick={() => openEditUser(u)}>EDIT</button
									>
									{#if u.id !== appState.user?.user_id}
										<button
											class="btn btn--danger"
											style="padding:0 0.6ch; font-size:0.8em"
											onclick={() => (delUser = u)}>DEL</button
										>
									{/if}
								</td>
							</tr>
						{/each}
						{#if allUsers.length === 0}
							<tr>
								<td colspan="4" class="dim" style="text-align:center;padding:1em">
									NO USERS FOUND
								</td>
							</tr>
						{/if}
					</tbody>
				</table>
				<div style="padding:0.4em 1ch">
					<button class="btn" onclick={openNewUser}>[F6] NEW USER</button>
				</div>
			</Panel>
		{/if}

		<!-- ── Change password ──────────────────────────────────────── -->
		<Panel title="CHANGE PASSWORD">
			<div style="padding:0.5em 1ch">
				<p class="dim" style="font-size:0.85em; margin-bottom:0.75em">
					Enter your current password to verify identity, then set a new one. Minimum 8
					characters.
				</p>
				<div class="field-row">
					<label for="pw-cur">CURRENT PW <span class="req">*</span></label>
					<!-- svelte-ignore a11y_autofocus -->
					<input
						id="pw-cur"
						type="password"
						bind:value={curPw}
						autocomplete="current-password"
						autofocus
						onkeydown={(e) => e.key === 'Enter' && document.getElementById('pw-new')?.focus()}
					/>
				</div>
				<div class="field-row">
					<label for="pw-new">NEW PW <span class="req">*</span></label>
					<input
						id="pw-new"
						type="password"
						bind:value={newPw}
						autocomplete="new-password"
						onkeydown={(e) => e.key === 'Enter' && document.getElementById('pw-conf')?.focus()}
					/>
				</div>
				<div class="field-row">
					<label for="pw-conf">CONFIRM PW <span class="req">*</span></label>
					<input
						id="pw-conf"
						type="password"
						bind:value={confPw}
						autocomplete="new-password"
						onkeydown={(e) => e.key === 'Enter' && changePassword()}
					/>
				</div>
				{#if newPw && confPw && newPw !== confPw}
					<div class="err" style="font-size:0.82em; padding:2px 1ch; margin-top:2px">
						▲ PASSWORDS DO NOT MATCH
					</div>
				{:else if newPw && newPw.length < 8}
					<div class="warn" style="font-size:0.82em; padding:2px 1ch; margin-top:2px">
						▲ MINIMUM 8 CHARACTERS
					</div>
				{/if}
				<div style="margin-top:0.75em">
					<button class="btn btn--primary" onclick={changePassword} disabled={saving}>
						{saving ? 'SAVING...' : '[F4] CHANGE PASSWORD'}
					</button>
				</div>
			</div>
		</Panel>

		<!-- ── Session info ─────────────────────────────────────────── -->
		<Panel title="SESSION">
			<div style="padding:0.5em 1ch">
				<p class="dim" style="font-size:0.85em; margin-bottom:0.5em">
					Browser session uses a 24-hour HttpOnly JWT cookie. API keys for external clients
					are managed under the KEYS tab.
				</p>
				<table style="border-collapse:collapse; width:100%">
					<tbody>
						<tr>
							<td class="accent" style="padding:3px 1ch; width:16ch">SCOPE</td>
							<td class="ok">FULL</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">SESSION TYPE</td>
							<td class="dim">JWT COOKIE · 24H TTL</td>
						</tr>
					</tbody>
				</table>
			</div>
		</Panel>
	</div>
</Shell>

<!-- ── New / Edit user dialog ───────────────────────────────────────────────── -->
{#if showUserForm}
	<Dialog
		title={editUser ? 'EDIT USER' : 'NEW USER'}
		onclose={() => (showUserForm = false)}
	>
		<!-- svelte-ignore a11y_autofocus -->
		<div class="field-row">
			<label for="fu-name">USERNAME <span class="req">*</span></label>
			<input id="fu-name" type="text" bind:value={fuName} autofocus />
		</div>
		<div class="field-row">
			{#if editUser}
				<label for="fu-pw">NEW PASSWORD</label>
			{:else}
				<label for="fu-pw">PASSWORD <span class="req">*</span></label>
			{/if}
			<input
				id="fu-pw"
				type="password"
				bind:value={fuPw}
				autocomplete="new-password"
				placeholder={editUser ? '(leave blank to keep)' : ''}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>ROLE</label>
			<DosSelect bind:value={fuRole} options={roleOptions} />
		</div>
		{#snippet footer()}
			<div class="btn-row">
				<button class="btn btn--primary" onclick={saveUser}>SAVE</button>
				<button class="btn" onclick={() => (showUserForm = false)}>CANCEL</button>
				{#if editUser && editUser.id !== appState.user?.user_id}
					<button
						class="btn btn--danger"
						onclick={() => {
							showUserForm = false;
							delUser = editUser;
						}}>DELETE</button
					>
				{/if}
			</div>
		{/snippet}
	</Dialog>
{/if}

{#if delUser}
	<Confirm
		message="DELETE USER '{delUser.username.toUpperCase()}'? THIS CANNOT BE UNDONE."
		onconfirm={doDeleteUser}
		oncancel={() => (delUser = null)}
	/>
{/if}
