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
	import { t } from '$lib/i18n';

	// ── Change password form ────────────────────────────────────────
	let curPw = $state('');
	let newPw = $state('');
	let confPw = $state('');
	let saving = $state(false);

	async function changePassword() {
		if (!curPw || !newPw || !confPw) {
			setStatus(t('status.all_pw_required'), 'error');
			return;
		}
		if (newPw !== confPw) {
			setStatus(t('status.pw_mismatch'), 'error');
			return;
		}
		if (newPw.length < 8) {
			setStatus(t('status.pw_tooshort'), 'error');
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
			setStatus(t('status.pw_changed'), 'ok');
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
				const body: { username?: string; password?: string; role?: 'admin' | 'user' } = {};
				if (fuName !== editUser.username) body.username = fuName;
				if (fuPw) body.password = fuPw;
				if (fuRole !== editUser.role) body.role = fuRole as 'admin' | 'user';
				await usersApi.update(editUser.id, body);
				setStatus(t('status.user_updated'), 'ok');
			} else {
				if (!fuPw) {
					setStatus(t('status.pw_required_new'), 'error');
					return;
				}
				await usersApi.create({ username: fuName, password: fuPw, role: fuRole as 'admin' | 'user' });
				setStatus(t('status.user_created'), 'ok');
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
			setStatus(t('status.user_deleted'), 'ok');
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
		{ n: 4, label: t('admin.fkey_save_pw'), action: changePassword },
		...(isAdmin ? [{ n: 6, label: t('admin.fkey_new_user'), action: openNewUser }] : []),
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
					{t('admin.warn_default_pw')}
				</span>
			</div>
		{/if}

		<!-- ── Account info ─────────────────────────────────────────── -->
		<Panel title={t('admin.panel_account')}>
			<div style="padding:0.5em 1ch">
				<table style="border-collapse:collapse; width:100%">
					<tbody>
						<tr>
							<td class="accent" style="padding:3px 1ch; width:16ch">{t('admin.field_username')}</td>
							<td class="bright">{appState.user?.username.toUpperCase() ?? '—'}</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">{t('admin.field_role')}</td>
							<td class={appState.user?.role === 'admin' ? 'accent' : 'dim'}>
								{appState.user?.role?.toUpperCase() ?? '—'}
							</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">{t('admin.field_user_id')}</td>
							<td class="dim" style="font-size:0.85em">{appState.user?.user_id ?? '—'}</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">{t('admin.field_auth_type')}</td>
							<td class="dim">{t('admin.session_jwt')}</td>
						</tr>
					</tbody>
				</table>
			</div>
		</Panel>

		<!-- ── User management (admin only) ─────────────────────────── -->
		{#if isAdmin}
			<Panel title={t('admin.panel_users')} meta={t('admin.users_meta', { count: allUsers.length })}>
				<table class="dtable">
					<colgroup>
						<col style="width:22ch" />
						<col style="width:8ch" />
						<col />
						<col style="width:14ch" />
					</colgroup>
					<thead>
						<tr>
							<th>{t('admin.col_username')}</th>
							<th>{t('admin.col_role')}</th>
							<th>{t('admin.col_created')}</th>
							<th>{t('admin.col_actions')}</th>
						</tr>
					</thead>
					<tbody>
						{#each allUsers as u}
							<tr>
								<td class="bright">
									{u.username}
									{#if u.id === appState.user?.user_id}
										<span class="dim" style="font-size:0.8em"> ({t('admin.you')})</span>
									{/if}
								</td>
								<td>
									<span class={u.role === 'admin' ? 'accent' : 'dim'}>
										{u.role === 'admin' ? t('admin.role_admin') : t('admin.role_user')}
									</span>
								</td>
								<td class="dim" style="font-size:0.85em">{u.created_at.slice(0, 10)}</td>
								<td style="white-space:nowrap">
									<button
										class="btn"
										style="padding:0 0.6ch; font-size:0.8em; margin-right:2px"
										onclick={() => openEditUser(u)}>{t('action.edit')}</button
									>
									{#if u.id !== appState.user?.user_id}
										<button
											class="btn btn--danger"
											style="padding:0 0.6ch; font-size:0.8em"
											onclick={() => (delUser = u)}>{t('action.del')}</button
										>
									{/if}
								</td>
							</tr>
						{/each}
						{#if allUsers.length === 0}
							<tr>
								<td colspan="4" class="dim" style="text-align:center;padding:1em">
									{t('admin.col_empty')}
								</td>
							</tr>
						{/if}
					</tbody>
				</table>
				<div style="padding:0.4em 1ch">
					<button class="btn" onclick={openNewUser}>[F6] {t('admin.fkey_new_user')}</button>
				</div>
			</Panel>
		{/if}

		<!-- ── Change password ──────────────────────────────────────── -->
		<Panel title={t('admin.panel_pw')}>
			<div style="padding:0.5em 1ch">
				<p class="dim" style="font-size:0.85em; margin-bottom:0.75em">
					{t('admin.pw_desc')}
				</p>
				<div class="field-row">
					<label for="pw-cur">{t('admin.pw_current')} <span class="req">*</span></label>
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
					<label for="pw-new">{t('admin.pw_new')} <span class="req">*</span></label>
					<input
						id="pw-new"
						type="password"
						bind:value={newPw}
						autocomplete="new-password"
						onkeydown={(e) => e.key === 'Enter' && document.getElementById('pw-conf')?.focus()}
					/>
				</div>
				<div class="field-row">
					<label for="pw-conf">{t('admin.pw_confirm')} <span class="req">*</span></label>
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
						▲ {t('status.pw_mismatch')}
					</div>
				{:else if newPw && newPw.length < 8}
					<div class="warn" style="font-size:0.82em; padding:2px 1ch; margin-top:2px">
						▲ {t('status.pw_tooshort')}
					</div>
				{/if}
				<div style="margin-top:0.75em">
					<button class="btn btn--primary" onclick={changePassword} disabled={saving}>
						{saving ? t('action.saving') : `[F4] ${t('admin.pw_submit')}`}
					</button>
				</div>
			</div>
		</Panel>

		<!-- ── Session info ─────────────────────────────────────────── -->
		<Panel title={t('admin.panel_session')}>
			<div style="padding:0.5em 1ch">
				<p class="dim" style="font-size:0.85em; margin-bottom:0.5em">
					{t('admin.session_desc')}
				</p>
				<table style="border-collapse:collapse; width:100%">
					<tbody>
						<tr>
							<td class="accent" style="padding:3px 1ch; width:16ch">{t('admin.session_scope')}</td>
							<td class="ok">{t('keys.scope_full')}</td>
						</tr>
						<tr>
							<td class="accent" style="padding:3px 1ch">{t('admin.session_type')}</td>
							<td class="dim">{t('admin.session_jwt_detail')}</td>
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
		title={editUser ? t('admin.dlg_edit_user') : t('admin.dlg_new_user')}
		onclose={() => (showUserForm = false)}
	>
		<!-- svelte-ignore a11y_autofocus -->
		<div class="field-row">
			<label for="fu-name">{t('admin.field_fu_username')} <span class="req">*</span></label>
			<input id="fu-name" type="text" bind:value={fuName} autofocus />
		</div>
		<div class="field-row">
			{#if editUser}
				<label for="fu-pw">{t('admin.field_fu_new_pw')}</label>
			{:else}
				<label for="fu-pw">{t('admin.field_fu_pw')} <span class="req">*</span></label>
			{/if}
			<input
				id="fu-pw"
				type="password"
				bind:value={fuPw}
				autocomplete="new-password"
				placeholder={editUser ? t('admin.field_fu_pw_hint') : ''}
			/>
		</div>
		<div class="field-row">
			<!-- svelte-ignore a11y_label_has_associated_control -->
			<label>{t('admin.field_fu_role')}</label>
			<DosSelect bind:value={fuRole} options={[
				{ value: 'user', label: t('admin.role_user') },
				{ value: 'admin', label: t('admin.role_admin') },
			]} />
		</div>
		{#snippet footer()}
			<div class="btn-row">
				<button class="btn btn--primary" onclick={saveUser}>{t('action.save')}</button>
				<button class="btn" onclick={() => (showUserForm = false)}>{t('action.cancel')}</button>
				{#if editUser && editUser.id !== appState.user?.user_id}
					<button
						class="btn btn--danger"
						onclick={() => {
							showUserForm = false;
							delUser = editUser;
						}}>{t('action.delete')}</button
					>
				{/if}
			</div>
		{/snippet}
	</Dialog>
{/if}

{#if delUser}
	<Confirm
		message={t('admin.confirm_del_user', { username: delUser.username.toUpperCase() })}
		onconfirm={doDeleteUser}
		oncancel={() => (delUser = null)}
	/>
{/if}
