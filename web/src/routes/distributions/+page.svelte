<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc, type Shown } from '#lib/calc.svelte.ts';
	import Choices from '#lib/Choices.svelte';
	import Field from '#lib/Field.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let kind = $state<'normal' | 'inverse' | 'density' | 'binomial' | 'poisson'>('normal');
	let mean = $state('0');
	let deviation = $state('1');
	let lower = $state('');
	let upper = $state('1.96');
	let area = $state('0.975');
	let at = $state('0');
	let trials = $state('10');
	let chance = $state('0.5');
	let rate = $state('4');
	let k = $state('5');

	const result = $derived(
		calc.run((engine): [string, Shown][] => {
			if (kind === 'normal')
				return [['Probability', engine.normalBetween(lower, upper, mean, deviation)]];
			if (kind === 'inverse') return [['x', engine.inverseNormal(area, mean, deviation)]];
			if (kind === 'density') return [['Density at x', engine.normalDensity(at, mean, deviation)]];
			const [exactly, atMost] =
				kind === 'binomial' ? engine.binomial(trials, chance, k) : engine.poisson(rate, k);
			return [
				[`Exactly ${k || 0}, P(X = k)`, exactly],
				[`At most ${k || 0}, P(X ≤ k)`, atMost]
			];
		})
	);
</script>

<ToolPage>
	<Choices
		label="Distribution"
		bind:value={kind}
		options={[
			['normal', 'Normal'],
			['inverse', 'Inverse normal'],
			['density', 'Normal density'],
			['binomial', 'Binomial'],
			['poisson', 'Poisson']
		]}
	/>
	<div class="flex flex-wrap gap-4">
		{#if kind === 'binomial'}
			<Field label="Number of trials n" bind:value={trials} />
			<Field label="Chance of success p" bind:value={chance} />
			<Field label="Successes k" bind:value={k} />
		{:else if kind === 'poisson'}
			<Field label="Mean λ" bind:value={rate} />
			<Field label="Events k" bind:value={k} />
		{:else}
			{#if kind === 'normal'}
				<Field label="Lower limit" bind:value={lower} placeholder="−∞" />
				<Field label="Upper limit" bind:value={upper} placeholder="∞" />
			{:else if kind === 'inverse'}
				<Field label="Area to the left" bind:value={area} />
			{:else}
				<Field label="x" bind:value={at} />
			{/if}
			<Field label="Mean μ" bind:value={mean} />
			<Field label="Standard deviation σ" bind:value={deviation} />
		{/if}
	</div>
	<Outcome outcome={result}>
		{#snippet children(rows)}
			<dl class="results">
				{#each rows as [label, answer] (label)}
					<dt>{label}</dt>
					<dd><Answer {answer} decimal /></dd>
				{/each}
			</dl>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>Which one to use</h2>
		<p>
			Normal gives the chance that a value falls between two limits; leave a limit empty for infinity.
			Inverse normal goes the other way, from an area to the value of x.
		</p>
		<p>
			Binomial counts successes in a fixed number of independent trials. Poisson counts events that
			happen at a steady average rate.
		</p>
	{/snippet}
</ToolPage>
