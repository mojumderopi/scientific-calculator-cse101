<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Field from '#lib/Field.svelte';
	import { toExpression } from '#lib/latex.ts';
	import MathInput from '#lib/MathInput.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import RadiansNote from '#lib/RadiansNote.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let f = $state('x^2');
	let from = $state('0');
	let to = $state('1');
	const result = $derived(
		calc.run((engine) =>
			engine.evaluate(`int(${toExpression(f)}, ${from || 0}, ${to || 0})`, false)
		)
	);
</script>

<ToolPage>
	<div class="flex flex-wrap items-end gap-4">
		<div class="label min-w-0 flex-1 basis-72">
			f(x)
			<MathInput label="Function of x" bind:value={f} class="field" />
		</div>
		<Field label="From x =" bind:value={from} />
		<Field label="To x =" bind:value={to} />
	</div>
	<RadiansNote {f} />
	<Outcome outcome={result}>
		{#snippet children(answer)}
			<Answer {answer} before={'\\int f(x)\\,\\mathrm{d}x='} boxed />
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			The area under f(x) between the two limits is found numerically with adaptive Gauss–Kronrod
			integration, which takes more samples where the curve changes quickly. Only the digits it can be
			sure of are shown.
		</p>
		<p>
			Limits can be expressions such as pi/2. If f(x) is not defined somewhere between the limits, or
			the area is infinite, the calculator says so instead of guessing.
		</p>
	{/snippet}
</ToolPage>
