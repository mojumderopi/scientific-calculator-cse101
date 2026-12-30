<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Field from '#lib/Field.svelte';
	import { toExpression } from '#lib/latex.ts';
	import MathInput from '#lib/MathInput.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let f = $state('x^2-3');
	let start = $state('-3');
	let end = $state('3');
	let step = $state('1');
	const rows = $derived(calc.run((engine) => engine.table(toExpression(f), start, end, step)));
</script>

<ToolPage>
	<div class="flex flex-wrap items-end gap-4">
		<div class="label min-w-0 flex-1 basis-full">
			f(x)
			<MathInput label="Function of x" bind:value={f} class="field" />
		</div>
		<Field label="Start" bind:value={start} />
		<Field label="End" bind:value={end} />
		<Field label="Step" bind:value={step} placeholder="1" />
	</div>
	<Outcome outcome={rows}>
		{#snippet children(rows)}
			<table class="values">
				<thead><tr><th><i>x</i></th><th><i>f</i>(<i>x</i>)</th></tr></thead>
				<tbody>
					{#each rows as { x, y, error }, i (i)}
						<tr>
							<td><Answer answer={x} brief /></td>
							<td>
								{#if y}<Answer answer={y} brief />{:else}<span class="text-red-pen">{error}</span
									>{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			The table lists f(x) for x from the start to the end, one step at a time. Rows where f(x) is not
			defined say why.
		</p>
		<p>Look for a change of sign in f(x): there is a root between those two values of x.</p>
	{/snippet}
</ToolPage>
