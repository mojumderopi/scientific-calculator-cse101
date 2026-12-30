<script lang="ts" generics="T extends string | number">
	type Props = { label: string; options: readonly (readonly [T, string])[]; value: T };
	let { label, options, value = $bindable() }: Props = $props();
	const name = $props.id();
</script>

<fieldset class="flex flex-wrap items-center gap-1">
	<legend class="sr-only">{label}</legend>
	{#each options as [option, text] (option)}
		<label class="choice cursor-pointer has-focus-visible:outline-2">
			<input type="radio" class="sr-only" {name} value={option} bind:group={value} />{text}
		</label>
	{/each}
</fieldset>
