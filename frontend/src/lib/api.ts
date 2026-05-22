const BASE = '/api';

class ApiError extends Error {
	constructor(
		public status: number,
		public code: string,
		message: string
	) {
		super(message);
	}
}

// Lazily imported to avoid circular dependency with stores
let _onUnauthenticated: (() => void) | null = null;
export function setUnauthenticatedHandler(fn: () => void) {
	_onUnauthenticated = fn;
}

async function req<T>(method: string, path: string, body?: unknown): Promise<T> {
	const res = await fetch(`${BASE}${path}`, {
		method,
		headers: body ? { 'Content-Type': 'application/json' } : {},
		body: body ? JSON.stringify(body) : undefined,
		credentials: 'include',
	});
	if (res.status === 204) return undefined as T;
	if (res.status === 401) {
		_onUnauthenticated?.();
		throw new ApiError(401, 'UNAUTHORIZED', 'Session expired. Please log in again.');
	}
	const data = await res.json().catch(() => ({}));
	if (!res.ok)
		throw new ApiError(res.status, data.error ?? 'ERROR', data.message ?? res.statusText);
	return data as T;
}

async function upload<T>(path: string, file: File): Promise<T> {
	const fd = new FormData();
	fd.append('file', file);
	const res = await fetch(`${BASE}${path}`, { method: 'POST', body: fd, credentials: 'include' });
	const data = await res.json().catch(() => ({}));
	if (!res.ok)
		throw new ApiError(res.status, data.error ?? 'ERROR', data.message ?? res.statusText);
	return data as T;
}

// ── Auth ─────────────────────────────────────────────────────────────────────
export const auth = {
	login: (username: string, password: string) =>
		req<{ message: string }>('POST', '/auth/login', { username, password }),
	logout: () => req<void>('POST', '/auth/logout'),
	me: () =>
		req<{ user_id: string; username: string; role: string; warn_default_password: boolean }>(
			'GET',
			'/auth/me'
		),
	changePassword: (current_password: string, new_password: string) =>
		req<{ message: string }>('PUT', '/auth/password', { current_password, new_password }),
};

// ── Types ────────────────────────────────────────────────────────────────────
export interface ItemType {
	id: string;
	name: string;
	slug: string;
	icon?: string;
	color?: string;
	sort_order: number;
	created_at: string;
}
export const types = {
	list: () => req<ItemType[]>('GET', '/v1/types'),
	get: (id: string) => req<ItemType>('GET', `/v1/types/${id}`),
	create: (b: Partial<ItemType>) => req<ItemType>('POST', '/v1/types', b),
	update: (id: string, b: Partial<ItemType>) => req<ItemType>('PUT', `/v1/types/${id}`, b),
	delete: (id: string) => req<void>('DELETE', `/v1/types/${id}`),
};

// ── Fields ───────────────────────────────────────────────────────────────────
export interface Field {
	id: string;
	type_id: string;
	key: string;
	label: string;
	field_type: string;
	options?: string;
	required: number;
	sort_order: number;
}
export interface CreateFieldBody {
	key: string;
	label: string;
	field_type: string;
	options?: string[];
	required?: boolean;
	sort_order?: number;
}
export interface UpdateFieldBody {
	label?: string;
	options?: string[];
	required?: boolean;
	sort_order?: number;
}
export const fields = {
	list: (typeId: string) => req<Field[]>('GET', `/v1/types/${typeId}/fields`),
	create: (typeId: string, b: CreateFieldBody) =>
		req<Field>('POST', `/v1/types/${typeId}/fields`, b),
	update: (typeId: string, fid: string, b: UpdateFieldBody) =>
		req<Field>('PUT', `/v1/types/${typeId}/fields/${fid}`, b),
	delete: (typeId: string, fid: string) =>
		req<void>('DELETE', `/v1/types/${typeId}/fields/${fid}`),
};

// ── Items ────────────────────────────────────────────────────────────────────
export interface FieldValue {
	field_id: string;
	key: string;
	label: string;
	field_type: string;
	value?: string;
}
export interface Image {
	id: string;
	filename: string;
	thumb_filename?: string;
	is_primary: boolean;
	sort_order: number;
	uploaded_at: string;
	url: string;
	thumb_url?: string;
}
export interface Item {
	id: string;
	type_id: string;
	name: string;
	series?: string;
	condition: string;
	box_status: string;
	source?: string;
	price_jpy?: number;
	location?: string;
	location_id?: string;
	notes?: string;
	asset_tag?: string;
	barcode?: string;
	acquired_at?: string;
	created_at: string;
	updated_at: string;
	item_type: ItemType;
	field_values: FieldValue[];
	images: Image[];
}
export interface Paginated<T> {
	data: T[];
	total: number;
	page: number;
	per_page: number;
	total_pages: number;
}
export interface ItemQuery {
	page?: number;
	per_page?: number;
	search?: string;
	type_id?: string;
	condition?: string;
	acquired_after?: string;
	acquired_before?: string;
}
export interface ItemWriteBody {
	name?: string;
	type_id?: string;
	series?: string;
	condition?: string;
	box_status?: string;
	source?: string;
	price_jpy?: number;
	location_id?: string;
	notes?: string;
	barcode?: string;
	acquired_at?: string;
	asset_tag?: string;
	field_values?: Record<string, unknown>;
}

export const items = {
	list: (q: ItemQuery = {}) => {
		const p = new URLSearchParams();
		if (q.page) p.set('page', String(q.page));
		if (q.per_page) p.set('per_page', String(q.per_page));
		if (q.search) p.set('search', q.search);
		if (q.type_id) p.set('type_id', q.type_id);
		if (q.condition) p.set('condition', q.condition);
		if (q.acquired_after) p.set('acquired_after', q.acquired_after);
		if (q.acquired_before) p.set('acquired_before', q.acquired_before);
		return req<Paginated<Item>>('GET', `/v1/items?${p}`);
	},
	get: (id: string) => req<Item>('GET', `/v1/items/${id}`),
	byTag: (tag: string) => req<Item>('GET', `/v1/items/by-tag/${encodeURIComponent(tag)}`),
	byBarcode: (bc: string) => req<Item[]>('GET', `/v1/items/by-barcode/${encodeURIComponent(bc)}`),
	create: (b: ItemWriteBody) => req<Item>('POST', '/v1/items', b),
	update: (id: string, b: ItemWriteBody) => req<Item>('PUT', `/v1/items/${id}`, b),
	delete: (id: string) => req<void>('DELETE', `/v1/items/${id}`),
	uploadImage: (id: string, file: File) => upload<Image>(`/v1/items/${id}/images`, file),
	deleteImage: (id: string, iid: string) => req<void>('DELETE', `/v1/items/${id}/images/${iid}`),
	setPrimary: (id: string, iid: string) =>
		req<void>('PUT', `/v1/items/${id}/images/${iid}/primary`),
	reorderImages: (id: string, order: ImageReorderEntry[]) =>
		req<void>('PUT', `/v1/items/${id}/images/reorder`, order),
	history: (id: string, page = 1) =>
		req<Paginated<HistoryEntry>>('GET', `/v1/items/${id}/history?page=${page}&per_page=50`),
};

export interface HistoryEntry {
	id: string;
	item_id: string;
	field: string;
	old_value?: string;
	new_value?: string;
	changed_at: string;
}
export interface ImageReorderEntry {
	id: string;
	sort_order: number;
}

// ── Locations ────────────────────────────────────────────────────────────────
export interface Location {
	id: string;
	parent_id?: string;
	name: string;
	code?: string;
	notes?: string;
	sort_order: number;
	created_at: string;
	updated_at: string;
}
export const locations = {
	list: () => req<Location[]>('GET', '/v1/locations'),
	tree: () => req<unknown[]>('GET', '/v1/locations/tree'),
	create: (b: Partial<Location>) => req<Location>('POST', '/v1/locations', b),
	update: (id: string, b: Partial<Location>) => req<Location>('PUT', `/v1/locations/${id}`, b),
	delete: (id: string) => req<void>('DELETE', `/v1/locations/${id}`),
};

// ── Stats ────────────────────────────────────────────────────────────────────
export interface Stats {
	total_items: number;
	total_value_jpy: number;
	items_by_type: { type_name: string; slug: string; count: number; value_jpy: number }[];
	items_by_condition: { condition: string; count: number }[];
	items_by_location: { location_name: string; count: number; value_jpy: number }[];
	acquisitions_by_month: { month: string; count: number }[];
	items_no_location: number;
	items_no_photo: number;
}
export const stats = { get: () => req<Stats>('GET', '/v1/stats') };

// ── Backup ───────────────────────────────────────────────────────────────────
export interface BackupLogEntry {
	id: string;
	operation: string;
	filename?: string;
	item_count?: number;
	notes?: string;
	created_at: string;
}
export const backup = {
	exportUrl: () => `${BASE}/v1/backup/export`,
	import: (payload: unknown) =>
		req<{ message: string; items_restored: number }>('POST', '/v1/backup/import', payload),
	log: () => req<BackupLogEntry[]>('GET', '/v1/backup/log'),
};

// ── API Keys ─────────────────────────────────────────────────────────────────
export interface ApiKey {
	id: string;
	label: string;
	key_prefix: string;
	last_used_at?: string;
	created_at: string;
	expires_at?: string;
	scope: string;
}
export interface CreateKeyBody {
	label: string;
	expires_at?: string;
	scope?: string;
}
export const keys = {
	list: () => req<ApiKey[]>('GET', '/v1/keys'),
	create: (body: CreateKeyBody) => req<ApiKey & { key: string }>('POST', '/v1/keys', body),
	delete: (id: string) => req<void>('DELETE', `/v1/keys/${id}`),
};

// ── Users (admin only) ───────────────────────────────────────────────────────
export interface User {
	id: string;
	username: string;
	role: 'admin' | 'user';
	created_at: string;
	updated_at: string;
}
export interface CreateUserBody {
	username: string;
	password: string;
	role?: 'admin' | 'user';
}
export interface UpdateUserBody {
	username?: string;
	password?: string;
	role?: 'admin' | 'user';
}
export const users = {
	list: () => req<User[]>('GET', '/v1/users'),
	create: (body: CreateUserBody) => req<User>('POST', '/v1/users', body),
	update: (id: string, body: UpdateUserBody) => req<User>('PUT', `/v1/users/${id}`, body),
	delete: (id: string) => req<void>('DELETE', `/v1/users/${id}`),
};

export { ApiError };
