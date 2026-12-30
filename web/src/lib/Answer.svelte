<script lang="ts">
	import { calc, decimalLatex, type Shown } from '#lib/calc.svelte.ts';

	type Props = {
		answer: Shown;
		/** LaTeX before the value, such as `x_1=` */
		before?: string;
		unit?: string;
		/** Draws the box around a final answer. */
		boxed?: boolean;
		/** For answers where a fraction would not help. */
		decimal?: boolean;
		/** Leaves out the second form, for tables. */
		brief?: boolean;
	};
	let {
		answer,
		before = '',
		unit,
		boxed = false,
		decimal = false,
		brief = false
	}: Props = $props();

	const forms = $derived.by(() => {
		const rounded = decimalLatex(answer.decimal);
		if (!answer.latex || answer.exact === answer.decimal) return [rounded];
		if (decimal) return [rounded];
		return calc.decimal ? [rounded, answer.latex] : [answer.latex, rounded];
	});
	/** Whether the decimal has all 15 digits, so it was probably rounded. */
	const sign = $derived(/\d{15}/.test(answer.decimal.replaceAll('.', '')) ? '\\approx ' : '=');
	const text = $derived(decimal ? answer.decimal : (answer.exact ?? answer.decimal));
</script>

<span class="inline-flex max-w-full flex-col items-end gap-1">
	<span class={['relative inline-block max-w-full', !brief && 'text-xl sm:text-2xl', boxed && 'px-3 py-2']}>
		{#if boxed}
			<svg class="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden="true">
				<rect width="100%" height="100%" pathLength="1" />
			</svg>
		{/if}
		<span class="sr-only">{text} {unit}</span>
		<span class="block overflow-x-auto overflow-y-hidden" aria-hidden="true">
			{#key before + forms[0]}<math-span>{before + forms[0]}</math-span>{/key}
			{#if unit}<span class="font-main">{unit}</span>{/if}
		</span>
	</span>
	{#if !brief && (forms[1] || answer.polar)}
		<span class="flex flex-wrap justify-end gap-x-4 text-pencil" aria-hidden="true">
			{#if forms[1]}{#key forms[1]}<math-span>{sign + forms[1]}</math-span>{/key}{/if}
			{#if answer.polar}{#key answer.polar}<math-span>{sign + decimalLatex(answer.polar)}</math-span>{/key}{/if}
		</span>
	{/if}
</span>

<style>
	rect {
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-dasharray: 1;
		animation: draw 0.35s ease-out;
	}
	@keyframes draw {
		from {
			stroke-dashoffset: 1;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		rect {
			animation: none;
		}
	}
</style>
