<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Choices from '#lib/Choices.svelte';
	import Field from '#lib/Field.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let degree = $state(2);
	/** From the constant term up, so that changing the degree keeps the others. */
	let coefficients = $state(['6', '-5', '1', '1', '1']);
	const powers = ['', 'x', 'x²', 'x³', 'x⁴'];

	const shownPowers = $derived([...Array(degree + 1).keys()].reverse());
	const roots = $derived(
		calc.run((engine) => engine.polynomial(coefficients.slice(0, degree + 1).reverse()))
	);
</script>

<ToolPage>
	<Choices
		label="Degree"
		bind:value={degree}
		options={[
			[2, 'Quadratic'],
			[3, 'Cubic'],
			[4, 'Quartic']
		]}
	/>
	<div class="flex flex-wrap items-center gap-2 font-main text-2xl">
		{#each shownPowers as power (power)}
			<span class="w-20"
				><Field
					bare
					label={power ? `Coefficient of ${powers[power]}` : 'Constant term'}
					bind:value={coefficients[power]}
				/></span
			>
			<span>{powers[power]} {power ? '+' : '= 0'}</span>
		{/each}
	</div>
	<Outcome outcome={roots}>
		{#snippet children(roots)}
			<ul class="flex flex-wrap gap-6">
				{#each roots as root, i (i)}
					<li><Answer answer={root} before={`x_{${i + 1}}=`} boxed /></li>
				{/each}
			</ul>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			A quadratic equation ax² + bx + c = 0 has the roots x = (−b ± √(b² − 4ac)) / 2a. When
			b² − 4ac is negative, the two roots are complex and are shown as a + bi.
		</p>
		<p>
			For cubic and quartic equations, rational roots are found exactly and divided out first. A root
			that appears more than once is listed once. You can type fractions and expressions as
			coefficients, such as 1/2 or sqrt(3).
		</p>
	{/snippet}
</ToolPage>
