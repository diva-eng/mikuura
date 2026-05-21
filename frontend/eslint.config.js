import tsPlugin from '@typescript-eslint/eslint-plugin';
import tsParser from '@typescript-eslint/parser';
import sveltePlugin from 'eslint-plugin-svelte';
import svelteParser from 'svelte-eslint-parser';

export default [
	// ── TypeScript files ─────────────────────────────────────────────────────
	{
		files: ['**/*.ts'],
		languageOptions: {
			parser: tsParser,
			parserOptions: { project: './tsconfig.json', tsconfigRootDir: import.meta.dirname },
		},
		plugins: { '@typescript-eslint': tsPlugin },
		rules: {
			...tsPlugin.configs.recommended.rules,
			'@typescript-eslint/no-unused-vars': ['warn', { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrorsIgnorePattern: '^_' }],
			'@typescript-eslint/no-explicit-any': 'warn',
			'@typescript-eslint/no-non-null-assertion': 'off', // we use ! assertions intentionally
		},
	},
	// ── Svelte files ─────────────────────────────────────────────────────────
	{
		files: ['**/*.svelte'],
		languageOptions: {
			parser: svelteParser,
			parserOptions: { parser: tsParser },
		},
		plugins: { svelte: sveltePlugin, '@typescript-eslint': tsPlugin },
		rules: {
			...sveltePlugin.configs.recommended.rules,
			'@typescript-eslint/no-unused-vars': ['warn', { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrorsIgnorePattern: '^_' }],
			'svelte/no-unused-svelte-ignore': 'warn',
		},
	},
	// ── Ignores ───────────────────────────────────────────────────────────────
	{
		ignores: ['dist/**', '.svelte-kit/**', 'node_modules/**', 'vite.config.ts'],
	},
];
