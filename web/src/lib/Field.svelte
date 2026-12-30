<script lang="ts">
	type Props = {
		label: string;
		value?: string;
		placeholder?: string;
		/** Shows the label only to screen readers, for grids. */
		bare?: boolean;
	};
	let { label, value = $bindable(''), placeholder = '0', bare = false }: Props = $props();
</script>

<label class="label">
	<span class={[bare && 'sr-only']}>{label}</span>
	<input
		bind:value
		{placeholder}
		class={bare ? 'w-full min-w-0 text-center' : 'w-40'}
		type="text"
		autocomplete="off"
		autocapitalize="off"
		spellcheck="false"
		onfocus={(event) => event.currentTarget.select()}
	/>
</label>
