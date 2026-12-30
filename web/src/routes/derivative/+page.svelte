<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Field from '#lib/Field.svelte';
	import { toExpression } from '#lib/latex.ts';
	import MathInput from '#lib/MathInput.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import RadiansNote from '#lib/RadiansNote.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let f = $state('x^3-2x');
	let at = $state('2');
	const result = $derived(
		calc.run((engine) => engine.evaluate(`diff(${toExpression(f)}, ${at || 0})`, false))
	);
</script>

<ToolPage>
	<div class="flex flex-wrap items-end gap-4">
		<div class="label min-w-0 flex-1 basis-72">
			f(x)
			<MathInput label="Function of x" bind:value={f} class="field" />
		</div>
		<Field label="At x =" bind:value={at} />
	</div>
	<RadiansNote {f} />
	<Outcome outcome={result}>
		{#snippet children(answer)}
			<Answer {answer} before="f'(x)=" boxed />
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			The derivative is the slope of f(x) at one point. It is found numerically from values of f very
			close to that point, using 50-digit numbers so that the result is good to 15 digits.
		</p>
		<p>At a corner, such as |x| at 0, there is no slope and the calculator says so.</p>
	{/snippet}
</ToolPage>
