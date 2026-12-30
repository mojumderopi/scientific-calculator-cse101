<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { calc, decimalLatex } from '#lib/calc.svelte.ts';
	import { constants } from '#lib/constants.ts';
	import { inApp } from '#lib/tools.ts';
	import ToolPage from '#lib/ToolPage.svelte';

	let search = $state('');
	let copied = $state('');
	const found = $derived(
		constants.filter(({ name, symbol }) =>
			`${name} ${symbol}`.toLowerCase().includes(search.trim().toLowerCase())
		)
	);
	const groups = $derived(Object.entries(Object.groupBy(found, (constant) => constant.group)));

	function use(value: string) {
		calc.pending = `\\left(${decimalLatex(value)}\\right)`;
		goto(resolve('/'));
	}
	async function copy({ name, value }: { name: string; value: string }) {
		await navigator.clipboard.writeText(value);
		copied = name;
	}
</script>

<ToolPage>
	<label class="label max-w-md"
		>Find a constant
		<input type="search" bind:value={search} placeholder="Planck, mass, c" /></label
	>
	{#each groups as [group, items] (group)}
		<section>
			<h2 class="mb-1">{group}</h2>
			<ul>
				{#each items ?? [] as constant (constant.name)}
					<li
						class="grid grid-cols-[3rem_1fr_auto] items-center gap-x-3 border-b border-dashed border-rule py-1.5 md:grid-cols-[3rem_1fr_1.3fr_auto]"
					>
						<span class="font-main text-xl italic">{constant.symbol}</span>
						<span>{constant.name}</span>
						<span class="col-span-2 col-start-2 row-start-2 font-main text-lg md:col-span-1 md:col-start-3 md:row-start-1">
							{constant.value.split('e')[0]}{#if constant.value.includes('e')}&nbsp;× 10<sup
									>{constant.value.split('e')[1].replace('-', '−')}</sup
								>{/if}
							{#each constant.unit.split(/\^(-?\d+)/) as part, i (i)}{#if i % 2}<sup
										>{part.replace('-', '−')}</sup
									>{:else}{part}{/if}{/each}
						</span>
						<span class="flex gap-1">
							<button
								class="plain"
								aria-label="Use {constant.name} in the calculator"
								onclick={() => use(constant.value)}>Use</button
							>
							<button class="plain" aria-label="Copy {constant.name}" onclick={() => copy(constant)}
								>{copied === constant.name ? 'Copied' : 'Copy'}</button
							>
						</span>
					</li>
				{/each}
			</ul>
		</section>
	{:else}
		<p>No constant has “{search}” in its name.</p>
	{/each}
	{#snippet about()}
		<h2>Where the values come from</h2>
		<p>
			These are the 2022 CODATA recommended values from the
			{#if inApp}
				NIST reference on constants (physics.nist.gov/cuu/Constants).
			{:else}
				<a class="underline" href="https://physics.nist.gov/cuu/Constants/"
					>NIST reference on constants</a
				>.
			{/if} Since 2019 the speed of light, the Planck constant, the elementary charge, the Boltzmann
			constant and the Avogadro constant are exact by definition. The others are measured or rounded.
		</p>
	{/snippet}
</ToolPage>
