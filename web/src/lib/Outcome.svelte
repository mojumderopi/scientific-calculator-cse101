<script lang="ts" generics="T">
	import type { Outcome } from '#lib/calc.svelte.ts';
	import type { Snippet } from 'svelte';

	let { outcome, children }: { outcome: Outcome<T>; children: Snippet<[T]> } = $props();
</script>

<div class="min-h-16" aria-live="polite">
	{#if outcome.error}
		<p class="text-red-pen">{outcome.error.message}</p>
	{:else if outcome.value !== undefined}
		{@render children(outcome.value)}
	{/if}
</div>
