<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	const title = $derived(page.status === 404 ? 'There is no page here' : 'This page did not load');
</script>

<svelte:head><title>{title}</title></svelte:head>

<article class="flex flex-col gap-2 p-4 md:p-8">
	<h1>{title}</h1>
	<p>Choose a tool from the menu, or <a class="underline" href={resolve('/')}>open the calculator</a>.</p>
</article>
