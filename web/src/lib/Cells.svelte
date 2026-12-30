<script lang="ts">
	import Field from '#lib/Field.svelte';

	type Props = { name: string; rows: number; cols: number; cells: string[][] };
	let { name, rows, cols, cells = $bindable() }: Props = $props();
</script>

<div class="bracket" style:grid-template-columns="repeat({cols}, minmax(2.5rem, 4.5rem))">
	{#each { length: rows }, row}
		{#each { length: cols }, col}
			<Field
				bare
				label={`${name}, row ${row + 1}, column ${col + 1}`}
				bind:value={cells[row][col]}
			/>
		{/each}
	{/each}
</div>
