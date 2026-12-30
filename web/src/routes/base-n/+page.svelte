<script lang="ts">
	import { calc } from '#lib/calc.svelte.ts';
	import Choices from '#lib/Choices.svelte';
	import { Base, baseN } from '#lib/engine/calc_core.js';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	const bases: [Base, string][] = [
		[Base.Dec, 'Decimal'],
		[Base.Hex, 'Hexadecimal'],
		[Base.Bin, 'Binary'],
		[Base.Oct, 'Octal']
	];
	let base = $state(Base.Dec);
	let input = $state('200 and 15');

	const result = $derived(
		calc.run(() => {
			const [bin, oct, dec, hex] = baseN(input, base);
			// bits are easier to read in fours
			return { bin: bin.replace(/\B(?=(.{4})+$)/g, ' '), oct, dec, hex };
		})
	);

	/** Keeps the value when the base changes. */
	function change(to: Base) {
		const { value } = result;
		if (value)
			input = { [Base.Bin]: value.bin.replaceAll(' ', ''), [Base.Oct]: value.oct, [Base.Hex]: value.hex, [Base.Dec]: value.dec }[to];
		base = to;
	}
</script>

<ToolPage>
	<Choices label="Base of the input" options={bases} bind:value={() => base, change} />
	<label class="label"
		>Number or calculation in {bases.find(([b]) => b === base)?.[1].toLowerCase()}
		<input
			class="w-full max-w-xl"
			bind:value={input}
			type="text"
			autocomplete="off"
			autocapitalize="off"
			spellcheck="false"
		/></label
	>
	<Outcome outcome={result}>
		{#snippet children({ bin, oct, dec, hex })}
			<dl class="results font-main text-xl">
				<dt>Decimal</dt>
				<dd>{dec}</dd>
				<dt>Hexadecimal</dt>
				<dd>{hex}</dd>
				<dt>Binary</dt>
				<dd class="break-words">{bin}</dd>
				<dt>Octal</dt>
				<dd>{oct}</dd>
			</dl>
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>What you can type</h2>
		<p>
			Use + − × ÷ and brackets, <b>mod</b> for the remainder, <b>and</b>, <b>or</b>, <b>xor</b> and
			<b>not</b> on the bits, and &lt;&lt; or &gt;&gt; to shift them.
		</p>
		<p>
			Numbers are 32-bit integers in two's complement, as on a Casio fx-991: −1 is FFFFFFFF in
			hexadecimal. Division drops the remainder.
		</p>
	{/snippet}
</ToolPage>
