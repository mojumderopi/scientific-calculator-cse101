<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import Answer from '#lib/Answer.svelte';
	import { calc, shown } from '#lib/calc.svelte.ts';
	import { tools } from '#lib/tools.ts';

	let text = $state('');
	let open = $state(false);
	let failed = $state(false);
	let field: HTMLInputElement;

	const outcome = $derived.by(() => {
		if (!text.trim()) return {};
		return calc.run((engine) => {
			const { kind, unit, complete, answers } = engine.quick(text, !failed);
			return { kind, unit, complete, answers: answers.map(shown) };
		});
	});
	const matches = $derived.by(() => {
		const words = text.toLowerCase().match(/[a-z]{3,}/g);
		if (!words || outcome.value) return [];
		return tools.filter(({ name, title }) =>
			words.every((word) => `${name} ${title}`.toLowerCase().includes(word))
		);
	});

	function enter() {
		failed = true;
		if (outcome.value) return;
		if (matches[0]) return visit(matches[0].path);
		const at = outcome.error?.position;
		if (at !== undefined) field.setSelectionRange(at, at + 1);
	}

	function visit(path: (typeof tools)[number]['path']) {
		text = '';
		field.blur();
		goto(resolve(path));
	}
</script>

<svelte:window
	onkeydown={(event) => {
		if ((event.ctrlKey || event.metaKey) && event.key === 'k') {
			event.preventDefault();
			field.focus();
			field.select();
		}
	}}
/>

<form
	role="search"
	class="min-w-0 flex-1 md:relative"
	onsubmit={(event) => {
		event.preventDefault();
		enter();
	}}
	onfocusin={() => (open = true)}
	onfocusout={(event) => {
		if (!event.currentTarget.contains(event.relatedTarget as Node)) open = false;
	}}
>
	<input
		bind:this={field}
		bind:value={text}
		oninput={() => (failed = false)}
		onkeydown={(event) => {
			if (event.key === 'Escape') field.blur();
		}}
		class="w-full"
		type="text"
		inputmode="search"
		autocomplete="off"
		autocapitalize="off"
		spellcheck="false"
		aria-label="Quick calculation (Ctrl+K)"
		placeholder="Try 5 km to mi, or x^2-5x+6=0"
	/>
	{#if open && (outcome.value || matches.length || failed)}
		<div
			class="absolute inset-x-2 top-full z-20 mt-1 rounded-sm md:inset-x-0 border border-ink bg-key p-3"
			aria-live="polite"
		>
			{#if outcome.value}
				<div class="flex flex-wrap items-center justify-end gap-x-6 gap-y-2">
					{#each outcome.value.answers as answer, i (i)}
						<Answer
							{answer}
							before={outcome.value.kind === 'roots' ? 'x=' : ''}
							unit={outcome.value.unit}
							decimal={outcome.value.kind === 'unit'}
						/>
					{/each}
				</div>
				{#if !outcome.value.complete}
					<p class="text-right text-pencil">There may be more solutions</p>
				{/if}
			{:else if matches.length}
				{#each matches as { path, name, description } (path)}
					<a class="block rounded-sm px-2 py-1 hover:bg-highlight" href={resolve(path)} onclick={() => visit(path)}>
						{name} <span class="text-sm text-pencil">{description}</span>
					</a>
				{/each}
			{:else if outcome.error}
				<p class="text-red-pen">{outcome.error.message}</p>
			{/if}
		</div>
	{/if}
</form>
