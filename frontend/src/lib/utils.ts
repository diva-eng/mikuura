/** Shared utility functions for the Mikuura DOS-style UI */

/** CSS class name (ok/fg/warn/err) for a condition value. */
export function condColor(c: string): string {
	return { MINT: 'ok', GOOD: 'fg', FAIR: 'warn', JUNK: 'err' }[c] ?? 'fg';
}

/** CSS variable string (var(--ok) etc.) for use in inline style attributes. */
export function condCss(c: string): string {
	return (
		{ MINT: 'var(--ok)', GOOD: 'var(--fg)', FAIR: 'var(--warn)', JUNK: 'var(--err)' }[c] ??
		'var(--fg)'
	);
}

/** Deterministic hue from type name → 12 evenly-spaced hsl colors, readable on dark bg. */
export function typeColor(name: string): string {
	let h = 0;
	for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) & 0xffff;
	return `hsl(${(h % 12) * 30}, 80%, 65%)`;
}

/** Format a price in JPY, or empty string if undefined. */
export function fmtPrice(p?: number): string {
	return p != null ? `¥${p.toLocaleString()}` : '';
}

/** Format an ISO date string to YYYY-MM-DD, or empty string if undefined. */
export function fmtDate(d?: string): string {
	return d ? d.slice(0, 10) : '';
}
