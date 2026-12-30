<script lang="ts">
	import '../app.css';
	import { afterNavigate, onNavigate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { angles, calc } from '#lib/calc.svelte.ts';
	import QuickBar from '#lib/QuickBar.svelte';
	import { inApp, tools } from '#lib/tools.ts';
	import { onMount } from 'svelte';

	let { children } = $props();
	let menu = $state(false);

	const links = tools.filter(({ path }) => !inApp || path !== '/download');
	const tool = $derived(tools.find((tool) => tool.path === page.route.id));

	onMount(() => {
		import('#lib/mathlive.ts');
		calc.load();
	});
	$effect(() => calc.save());
	afterNavigate(() => (menu = false));
	onNavigate(() => window.mathVirtualKeyboard?.hide());
</script>

<svelte:head>
	{#if tool}
		<title>{tool.title}</title>
		<meta name="description" content={tool.description} />
	{/if}
</svelte:head>

<div class="page">
	<header>
		<a href={resolve('/')} class="hidden font-main text-lg leading-tight font-bold md:block"
			>Scientific Calculator</a
		>
		<button class="plain md:hidden" aria-expanded={menu} onclick={() => (menu = !menu)}>Tools</button>
		<QuickBar />
		<!-- one button that goes through the units, where there is no room for three -->
		<button
			class="choice bg-highlight text-ink md:hidden"
			aria-label="Angle unit: {angles[calc.angle].title}"
			onclick={() => (calc.angle = (calc.angle + 1) % angles.length)}
			>{angles[calc.angle].name}</button
		>
		<div class="hidden items-center md:flex" role="group" aria-label="Angle unit">
			{#each angles as { mode, name, title } (mode)}
				<button
					class="choice"
					{title}
					aria-pressed={calc.angle === mode}
					onclick={() => (calc.angle = mode)}>{name}</button
				>
			{/each}
		</div>
		<button
			class="choice whitespace-nowrap"
			title="Show decimals before exact values"
			aria-label="Decimals first"
			aria-pressed={calc.decimal}
			onclick={() => (calc.decimal = !calc.decimal)}>S⇔D</button
		>
	</header>

	<nav class={{ open: menu }} aria-label="Tools">
		{#each links as { path, name, group }, i (path)}
			{#if i > 0 && links[i - 1].group !== group}<hr />{/if}
			<a
				href={resolve(path)}
				class="choice block"
				aria-current={path === page.route.id ? 'page' : undefined}>{name}</a
			>
		{/each}
	</nav>

	<main>{@render children()}</main>
</div>

<style>
	.page {
		display: grid;
		grid-template: auto 1fr / 100%;
		height: 100dvh;
	}
	header {
		display: flex;
		position: relative;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.5rem;
		border-bottom: 3px double var(--color-rule);
	}
	nav {
		display: none;
		overflow-y: auto;
		padding: 0.75rem;
		background: var(--color-pad);
	}
	nav hr {
		margin-block: 0.5rem;
		border-color: var(--color-rule);
	}
	nav.open {
		display: block;
		grid-area: 2 / 1;
		z-index: 10;
	}
	main {
		/* holds the hidden radio buttons, which would stretch the page otherwise */
		position: relative;
		grid-area: 2 / 1;
		min-width: 0;
		overflow-y: auto;
	}
	@media (min-width: 48rem) {
		.page {
			grid-template: auto 1fr / 14.5rem 1fr;
		}
		header {
			display: grid;
			grid-area: 1 / 1 / auto / span 2;
			grid-template-columns: 12.5rem 1fr auto auto;
			gap: 1rem;
			padding: 0.625rem 1rem;
		}
		nav,
		nav.open {
			display: block;
			border-right: 3px double var(--color-rule);
		}
		main {
			grid-area: 2 / 2;
		}
	}
</style>
