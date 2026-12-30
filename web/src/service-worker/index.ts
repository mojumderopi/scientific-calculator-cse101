import { version } from '$app/env';
import { assets, immutable, prerendered } from '$app/manifest';
import { resolve } from '$app/paths';
import { self } from '$app/service-worker';

const CACHE = `calculator-${version}`;
const FILES: string[] = [...immutable, ...assets, ...prerendered].map(({ path }) =>
	resolve(path as '')
);

// The whole site is a few megabytes, so all of it is stored on the first visit
self.addEventListener('install', (event) => {
	event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES)));
});

self.addEventListener('activate', (event) => {
	event.waitUntil(
		caches.keys().then((keys) => {
			const old = keys.filter((key) => key.startsWith('calculator-') && key !== CACHE);
			return Promise.all(old.map((key) => caches.delete(key)));
		})
	);
});

self.addEventListener('fetch', (event) => {
	const { pathname, origin } = new URL(event.request.url);
	if (event.request.method !== 'GET' || origin !== self.location.origin) return;
	if (!FILES.includes(pathname)) return;
	event.respondWith(
		caches.open(CACHE).then(async (cache) => (await cache.match(pathname)) ?? fetch(event.request))
	);
});
