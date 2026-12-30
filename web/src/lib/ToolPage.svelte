<script lang="ts">
	import { page } from '$app/state';
	import { tools } from '#lib/tools.ts';
	import type { Snippet } from 'svelte';

	let { children, about }: { children: Snippet; about: Snippet } = $props();
	const tool = $derived(tools.find((tool) => tool.path === page.route.id));
</script>

<article class="flex max-w-4xl flex-col gap-6 p-4 md:p-8">
	<header>
		<h1>{tool?.title}</h1>
		<p class="max-w-prose text-pencil">{tool?.description}</p>
	</header>
	{@render children()}
	<section class="flex max-w-prose flex-col gap-2 border-t border-rule pt-4">
		{@render about()}
	</section>
</article>
