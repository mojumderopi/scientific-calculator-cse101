<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc } from '#lib/calc.svelte.ts';
	import Cells from '#lib/Cells.svelte';
	import Choices from '#lib/Choices.svelte';
	import Outcome from '#lib/Outcome.svelte';
	import ToolPage from '#lib/ToolPage.svelte';

	const operations = [
		['determinant', 'Determinant'],
		['inverse', 'Inverse'],
		['transpose', 'Transpose'],
		['rref', 'Row reduce'],
		['add', 'A + B'],
		['subtract', 'A − B'],
		['multiply', 'A × B']
	] as const;
	const sizes = [1, 2, 3, 4];
	const grid = (values: string[][]) =>
		sizes.map((_, row) => sizes.map((_, col) => values[row]?.[col] ?? ''));

	let operation = $state<(typeof operations)[number][0]>('determinant');
	let rows = $state(2);
	let cols = $state(2);
	let columnsOfB = $state(2);
	let a = $state(grid([['1', '2'], ['3', '4']]));
	let b = $state(grid([['1', '0'], ['0', '1']]));

	const pair = $derived(['add', 'subtract', 'multiply'].includes(operation));
	/** The size of B follows from A, apart from its columns in a product. */
	const sizeOfB = $derived(operation === 'multiply' ? [cols, columnsOfB] : [rows, cols]);
	const used = (cells: string[][], rows: number, cols: number) =>
		cells.slice(0, rows).flatMap((row) => row.slice(0, cols));

	const result = $derived(
		calc.run((engine) =>
			engine.matrix(
				operation,
				used(a, rows, cols),
				cols,
				pair ? used(b, sizeOfB[0], sizeOfB[1]) : [],
				pair ? sizeOfB[1] : 1
			)
		)
	);
</script>

<ToolPage>
	<Choices label="Operation" options={operations} bind:value={operation} />
	<div class="flex flex-wrap gap-8">
		<div class="flex flex-col gap-3">
			<div class="flex items-center gap-2">
				<h2>A</h2>
				<select bind:value={rows} aria-label="Rows of A">
					{#each sizes as size (size)}<option value={size}>{size}</option>{/each}
				</select>
				×
				<select bind:value={cols} aria-label="Columns of A">
					{#each sizes as size (size)}<option value={size}>{size}</option>{/each}
				</select>
			</div>
			<Cells name="A" {rows} {cols} bind:cells={a} />
		</div>
		{#if pair}
			<div class="flex flex-col gap-3">
				<div class="flex min-h-11 items-center gap-2">
					<h2>B</h2>
					{#if operation === 'multiply'}
						{cols} ×
						<select bind:value={columnsOfB} aria-label="Columns of B">
							{#each sizes as size (size)}<option value={size}>{size}</option>{/each}
						</select>
					{:else}
						{rows} × {cols}
					{/if}
				</div>
				<Cells name="B" rows={sizeOfB[0]} cols={sizeOfB[1]} bind:cells={b} />
			</div>
		{/if}
	</div>
	<Outcome outcome={result}>
		{#snippet children(result)}
			{#if operation === 'determinant'}
				<Answer answer={result.cells[0]} before="\det A=" boxed />
			{:else}
				<div
					class="bracket w-fit max-w-full overflow-x-auto"
					style:grid-template-columns="repeat({result.cols}, auto)"
				>
					{#each result.cells as cell, i (i)}
						<span class="px-3 text-center"><Answer answer={cell} brief /></span>
					{/each}
				</div>
			{/if}
		{/snippet}
	</Outcome>
	{#snippet about()}
		<h2>How it works</h2>
		<p>
			Results are exact fractions, worked out by row reduction. Press S⇔D at the top to see decimals.
			An empty cell counts as 0, and a cell can hold an expression such as sqrt(2)/2.
		</p>
		<p>
			A determinant and an inverse need a square matrix, and a matrix with determinant 0 has no
			inverse. Row reduce gives the reduced row echelon form.
		</p>
	{/snippet}
</ToolPage>
