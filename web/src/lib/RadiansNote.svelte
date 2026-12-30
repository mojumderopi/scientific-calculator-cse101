<script lang="ts">
	import { calc } from '#lib/calc.svelte.ts';
	import { AngleMode } from '#lib/engine/calc_core.js';

	let { f }: { f: string } = $props();
</script>

{#if calc.angle !== AngleMode.Rad && /\\(sin|cos|tan)\b/.test(f)}
	<p class="flex flex-wrap items-center gap-2">
		Calculus formulas for sin, cos and tan expect radians.
		<button class="plain" onclick={() => (calc.angle = AngleMode.Rad)}>Use radians</button>
	</p>
{/if}
