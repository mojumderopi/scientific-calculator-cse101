<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Choices from '#lib/Choices.svelte';
	import Field from '#lib/Field.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	const names = ['x', 'y', 'z', 't'];
	let unknowns = $state(2);
	let left = $state([
		['1', '1', '', ''],
		['1', '-1', '', ''],
		['', '', '1', ''],
		['', '', '', '1']
	]);
	let right = $state(['3', '1', '', '']);

	const solution = $derived(
		calc.run((engine) =>
			engine.linear(
				left.slice(0, unknowns).flatMap((row, i) => [...row.slice(0, unknowns), right[i]]),
				unknowns + 1
			)
		)
	);
</script>

<ToolPage>
	<Choices
		label="Number of unknowns"
		bind:value={unknowns}
		options={[
			[2, '2 unknowns'],
			[3, '3 unknowns'],
			[4, '4 unknowns']
		]}
	/>
	<div class="flex flex-col gap-2 font-main text-xl">
		{#each { length: unknowns }, row}
			<div class="flex items-center gap-1 sm:gap-2">
				{#each { length: unknowns }, col}
					<span class="w-20 min-w-0"
						><Field
							bare
							label={`Equation ${row + 1}, coefficient of ${names[col]}`}
							bind:value={left[row][col]}
						/></span
					>
					<span class="whitespace-nowrap"
						><i>{names[col]}</i> {col + 1 < unknowns ? '+' : '='}</span
					>
				{/each}
				<span class="w-20 min-w-0"
					><Field bare label={`Equation ${row + 1}, right side`} bind:value={right[row]} /></span
				>
			</div>
		{/each}
	</div>
	<Outcome outcome={solution}>
		{#snippet children(values)}
			<ul class="flex flex-wrap gap-6">
				{#each values as value, i (i)}
					<li><Answer answer={value} before={`${names[i]}=`} boxed /></li>
				{/each}
			</ul>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			The equations are solved by elimination with exact fractions, so 1/3 stays 1/3 and no digits are
			lost. An empty field counts as 0.
		</p>
		<p>
			If the equations contradict each other there is no solution, and if one of them follows from the
			others there are infinitely many. The calculator tells you which it is.
		</p>
	{/snippet}
</ToolPage>
