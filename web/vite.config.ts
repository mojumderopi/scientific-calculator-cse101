import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			adapter: adapter({ fallback: '404.html' }),
			// GitHub Pages serves the site from /<repository>
			paths: { base: (process.env.BASE_PATH ?? '') as '' | `/${string}` },
			// the desktop app has all its files already, and a cache would hide updates
			serviceWorker: process.env.TAURI_ENV_PLATFORM ? { register: false } : { register: true }
		})
	],
	envPrefix: ['VITE_', 'TAURI_ENV_'],
	test: { include: ['src/**/*.test.ts'] }
});
