<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Field from '#lib/Field.svelte';
	import { toExpression } from '#lib/latex.ts';
	import MathInput from '#lib/MathInput.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import RadiansNote from '#lib/RadiansNote.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let equation = $state('\\exponentialE^x=3x');
	let guess = $state('0');
	const found = $derived(calc.run((engine) => engine.solve(toExpression(equation), guess)));
</script>

<ToolPage>
	<div class="flex flex-wrap items-end gap-4">
		<div class="label min-w-0 flex-1 basis-72">
			Equation in x
			<MathInput label="Equation in x" bind:value={equation} class="field" />
		</div>
		<Field label="Start looking near" bind:value={guess} />
	</div>
	<RadiansNote f={equation} />
	<Outcome outcome={found}>
		{#snippet children(found)}
			<div class="flex flex-wrap items-center gap-6">
				{#each found.answers as answer, i (i)}
					<Answer {answer} before="x=" boxed />
				{/each}
				{#if !found.complete}
					<p class="text-pencil">
						There may be more solutions. Try another starting value to find them.
					</p>
				{/if}
			</div>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			Write any equation in x. Polynomial equations give all their roots at once. For anything else,
			the solver looks for a solution near the starting value, closes in on it, and refines it to 15
			digits.
		</p>
		<p>
			Other letters use the values stored in the calculator. An equation such as sin(x) = 0.5 has many
			solutions, and the starting value decides which one you get.
		</p>
	{/snippet}
</ToolPage>
