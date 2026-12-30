<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc, type Shown } from '#lib/calc.svelte.ts';
	import Cells from '#lib/Cells.svelte';
	import Choices from '#lib/Choices.svelte';
	import ToolPage from '#lib/ToolPage.svelte';
	import { angles } from '#lib/calc.svelte.ts';

	let size = $state(3);
	let a = $state([['1', '2', '3']]);
	let b = $state([['4', '5', '6']]);

	const results = $derived(
		(
			[
				['Dot product A · B', 'dot'],
				['Cross product A × B', 'cross'],
				['Magnitude of A', 'magnitude', 'a'],
				['Magnitude of B', 'magnitude', 'b'],
				[`Angle between A and B, in ${angles[calc.angle].title.toLowerCase()}`, 'angle'],
				['A + B', 'add'],
				['A − B', 'subtract']
			] as const
		).map(([label, operation, of]) => {
			const [first, second] = [a, b].map(([row]) => row.slice(0, size));
			const outcome = calc.run((engine): Shown[] =>
				engine.vector(operation, of === 'b' ? second : first, second)
			);
			return { label, outcome };
		})
	);
</script>

<ToolPage>
	<Choices
		label="Dimensions"
		bind:value={size}
		options={[
			[2, '2 dimensions'],
			[3, '3 dimensions']
		]}
	/>
	<div class="flex flex-wrap gap-8">
		<div class="flex items-center gap-3">
			<h2>A</h2>
			<Cells name="A" rows={1} cols={size} bind:cells={a} />
		</div>
		<div class="flex items-center gap-3">
			<h2>B</h2>
			<Cells name="B" rows={1} cols={size} bind:cells={b} />
		</div>
	</div>
	<dl class="results" aria-live="polite">
		{#each results as { label, outcome } (label)}
			<dt>{label}</dt>
			<dd>
				{#if outcome.error}
					<span class="text-red-pen">{outcome.error.message}</span>
				{:else if outcome.value}
					{#each outcome.value as answer, i (i)}
						<Answer {answer} brief={outcome.value.length > 1} />
					{/each}
				{/if}
			</dd>
		{/each}
	</dl>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			The dot product A · B = |A||B| cos θ is 0 when the vectors are perpendicular. The cross product
			A × B is perpendicular to both, and its length is the area of the parallelogram they span.
		</p>
		<p>In 2 dimensions the cross product points out of the plane, so its first two parts are 0.</p>
	{/snippet}
</ToolPage>
