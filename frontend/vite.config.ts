import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
	plugins: [sveltekit()],
	resolve: {
		alias: {
			// Explicit alias so Vite SSR can find the .svelte.ts i18n module
			// (directory index resolution doesn't work in Vite's SSR module runner)
			'$lib/i18n': path.resolve('./src/lib/i18n/index.svelte.ts'),
		}
	},
	server: {
		proxy: {
			'/api': 'http://localhost:3000',
			'/images': 'http://localhost:3000',
		}
	}
});
