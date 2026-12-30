<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import { units } from '#lib/engine/calc_core.js';
	import Field from '#lib/Field.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	let amount = $state('1');
	let from = $state('m');

	const groups = $derived(
		calc.ready ? Object.entries(Object.groupBy(units(), (unit) => unit.quantity)) : []
	);
	const others = $derived(
		groups.map(([, units]) => units ?? []).find((units) => units.some((u) => u.symbol === from))
	);
	const results = $derived(
		calc.run((engine) =>
			(others ?? []).map(({ name, symbol }) => ({
				name,
				symbol,
				answer: engine.convert(amount, from, symbol)
			}))
		)
	);
</script>

<ToolPage>
	<div class="flex flex-wrap gap-4">
		<Field label="Amount" bind:value={amount} />
		<label class="label"
			>Unit
			<select bind:value={from}>
				{#each groups as [quantity, units] (quantity)}
					<optgroup label={quantity}>
						{#each units ?? [] as { name, symbol } (symbol)}
							<option value={symbol}>{name} ({symbol})</option>
						{/each}
					</optgroup>
				{/each}
			</select></label
		>
	</div>
	<Outcome outcome={results}>
		{#snippet children(rows)}
			<dl class="results">
				{#each rows as { name, symbol, answer } (symbol)}
					<dt>{name}</dt>
					<dd><Answer {answer} unit={symbol} decimal /></dd>
				{/each}
			</dl>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>Faster from the top of any page</h2>
		<p>
			Type a conversion such as 5 km to mi or 98.6 °F to °C in the bar at the top. Conversions use the
			exact definitions of the units, so 1 inch is exactly 25.4 mm.
		</p>
	{/snippet}
</ToolPage>
