<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Choices from '#lib/Choices.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let x = $state('1, 2, 3, 4, 5');
	let y = $state('');
	let degree = $state(1);
	const list = (text: string) => text.split(/[\s,;]+/).filter(Boolean);

	const summary = $derived(calc.run((engine) => engine.summary(list(x))));
	const fit = $derived(
		calc.run((engine) => {
			const values = engine.regression(list(x), list(y), degree);
			const r2 = values.pop()!;
			const falling = values[1].decimal.startsWith('-') ? '-' : '';
			// r only has a meaning for a straight line
			const r = degree === 1 ? engine.evaluate(`${falling}sqrt(${r2.decimal})`, false) : undefined;
			return { values, r2, r };
		})
	);
</script>

<ToolPage>
	<div class="grid gap-4 md:grid-cols-2">
		<label class="label"
			>Values of x, separated by commas, spaces or lines
			<textarea bind:value={x} rows="4" spellcheck="false" autocapitalize="off"></textarea></label
		>
		<label class="label"
			>Values of y, for regression (optional)
			<textarea bind:value={y} rows="4" spellcheck="false" autocapitalize="off"></textarea></label
		>
	</div>
	<Outcome outcome={summary}>
		{#snippet children(rows)}
			<dl class="results">
				{#each rows as { name, answer } (name)}
					<dt>{name}</dt>
					<dd><Answer {answer} decimal /></dd>
				{/each}
			</dl>
		{/snippet}
	</Outcome>
	{#if y.trim()}
		<h2>Regression</h2>
		<Choices
			label="Shape of the curve"
			bind:value={degree}
			options={[
				[1, 'Straight line'],
				[2, 'Parabola']
			]}
		/>
		<Outcome outcome={fit}>
			{#snippet children({ values, r2, r })}
				<p class="mb-3 font-main text-xl">
					<i>y</i> = <i>a</i> + <i>bx</i>{#if values.length > 2}&nbsp;+ <i>cx</i>²{/if}
				</p>
				<dl class="results">
					{#each values as answer, i (i)}
						<dt class="font-main italic">{'abc'[i]}</dt>
						<dd><Answer {answer} decimal /></dd>
					{/each}
					{#if r}
						<dt><span>Correlation coefficient <i>r</i></span></dt>
						<dd><Answer answer={r} decimal /></dd>
					{/if}
					<dt><span><i>r</i>², the share of the variation explained</span></dt>
					<dd><Answer answer={r2} decimal /></dd>
				</dl>
			{/snippet}
		</Outcome>
	{/if}
	{#snippet about()}
		<h2>Which standard deviation?</h2>
		<p>
			Use the population value when your numbers are the whole group, and the sample value when they
			are a sample from a larger group. They are σ and s on a Casio calculator.
		</p>
		<p>
			The quartiles are the medians of the lower and upper half of the sorted numbers, without the
			middle number when there is an odd count.
		</p>
	{/snippet}
</ToolPage>
