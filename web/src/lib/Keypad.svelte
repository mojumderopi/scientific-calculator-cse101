<script lang="ts" module>
	export type Key = {
		/** Shown on the key; may contain `<sup>`. */
		label: string;
		name: string;
		/** LaTeX to insert: `#@` takes what is left of the cursor, `#?` is an empty box. */
		insert: string;
		/** Works on the number before it, so after a result it continues from Ans. */
		after?: boolean;
	};

	const key = (label: string, name: string, insert: string, after = false): Key => ({
		label,
		name,
		insert,
		after
	});
	const call = (name: string) => `${name}\\left(#?\\right)`;
	const pair = (name: string) => `\\operatorname{${name}}\\left(#?,#?\\right)`;
	const inverse = (name: string) =>
		key(`${name}<sup>−1</sup>`, `Inverse ${name}`, `\\${name}^{-1}\\left(#?\\right)`);

	/** Each key, then what it does with Shift on. */
	const functions: [Key, Key?][] = [
		[key('∫', 'Integral', '\\int_{#?}^{#?}#?\\,\\mathrm{d}x')],
		[
			key('d/dx', 'Derivative at a point', '\\frac{\\mathrm{d}}{\\mathrm{d}x}\\left(#?\\right)_{x=#?}')
		],
		[
			key('Σ', 'Sum', '\\sum_{x=#?}^{#?}\\left(#?\\right)'),
			key('Π', 'Product', '\\prod_{x=#?}^{#?}\\left(#?\\right)')
		],
		[key('a/b', 'Fraction', '\\frac{#@}{#?}', true)],
		[key('x<sup>2</sup>', 'Square', '#@^2', true), key('x<sup>3</sup>', 'Cube', '#@^3', true)],
		[
			key('x<sup>n</sup>', 'Power', '#@^{#?}', true),
			key('x<sup>−1</sup>', 'Reciprocal', '#@^{-1}', true)
		],
		[key('√', 'Square root', '\\sqrt{#?}'), key('<sup>3</sup>√', 'Cube root', '\\sqrt[3]{#?}')],
		[key('<sup>n</sup>√', 'Root', '\\sqrt[#?]{#?}')],
		[key('|x|', 'Absolute value', '\\left|#?\\right|')],
		[key('sin', 'Sine', call('\\sin')), inverse('sin')],
		[key('cos', 'Cosine', call('\\cos')), inverse('cos')],
		[key('tan', 'Tangent', call('\\tan')), inverse('tan')],
		[
			key('ln', 'Natural logarithm', call('\\ln')),
			key('e<sup>x</sup>', 'Exponential', '\\exponentialE^{#?}')
		],
		[
			key('log', 'Logarithm, base 10', call('\\log')),
			key('10<sup>x</sup>', 'Power of ten', '10^{#?}')
		],
		[key('log<sub>b</sub>', 'Logarithm, any base', '\\log_{#?}\\left(#?\\right)')],
		[key('sinh', 'Hyperbolic sine', call('\\sinh')), inverse('sinh')],
		[key('cosh', 'Hyperbolic cosine', call('\\cosh')), inverse('cosh')],
		[key('tanh', 'Hyperbolic tangent', call('\\tanh')), inverse('tanh')],
		[key('n!', 'Factorial', '!', true)],
		[key('nCr', 'Combinations', pair('nCr')), key('nPr', 'Permutations', pair('nPr'))],
		[
			key('gcd', 'Greatest common divisor', pair('gcd')),
			key('lcm', 'Least common multiple', pair('lcm'))
		],
		[key('(', 'Open bracket', '(')],
		[key(')', 'Close bracket', ')')],
		[key('π', 'Pi', '\\pi')],
		[key('e', 'e', '\\exponentialE')],
		[key('%', 'Percent', '\\%', true)]
	];
	const real: [Key, Key?] = [key('x<sup>−1</sup>', 'Reciprocal', '#@^{-1}', true)];
	const imaginary: [Key, Key?] = [
		key('i', 'i', '\\imaginaryI'),
		key('∠', 'Angle, for polar form', '\\angle', true)
	];
	const complexOnly: [Key, Key?] = [
		key('arg', 'Argument', call('\\operatorname{arg}')),
		key('conj', 'Conjugate', call('\\operatorname{conj}'))
	];

	const digit = (label: string) => key(label, label, label);
	const digits = {
		left: ['7', '8', '9', '4', '5', '6', '1', '2', '3', '0', '.'].map(digit),
		plus: key('+', 'Plus', '+', true),
		minus: key('−', 'Minus', '-', true),
		times: key('×', 'Times', '\\times', true),
		divide: key('÷', 'Divide', '\\frac{#@}{#?}', true),
		power: key('×10<sup>x</sup>', 'Times ten to the power', '\\times10^{#?}', true),
		ans: key('Ans', 'Last answer', '\\operatorname{Ans}')
	};
	export const letters = ['A', 'B', 'C', 'D', 'E', 'F', 'x', 'y'];
</script>

<script lang="ts">
	import { calc } from '#lib/calc.svelte.ts';

	type Props = {
		complex: boolean;
		onkey: (key: Key) => void;
		onstore: (letter: string) => void;
		oncommand: (command: 'deleteBackward' | 'moveToPreviousChar') => void;
		onright: () => void;
		onclear: () => void;
		onequals: () => void;
	};
	let { complex, onkey, onstore, oncommand, onright, onclear, onequals }: Props = $props();
	let shift = $state(false);
	let storing = $state(false);

	const keys = $derived(
		complex ? [...functions.slice(0, -1), imaginary, complexOnly] : [...functions, real]
	);

	function press(key: Key) {
		shift = false;
		onkey(key);
	}
</script>

{#snippet face(key: Key, style: string)}
	<button class={['key', style]} aria-label={key.name} onclick={() => press(key)}>
		<!-- eslint-disable-next-line svelte/no-at-html-tags -- labels are the constants above -->
		{@html key.label}
	</button>
{/snippet}

<!-- keeps the cursor in the input while keys are pressed -->
<div class="keypad" role="group" aria-label="Keypad" onpointerdown={(e) => e.preventDefault()}>
	<div class="letters">
		<button
			class="letter store"
			aria-pressed={storing}
			title="Store the last answer in a letter"
			disabled={!calc.memory.Ans}
			onclick={() => (storing = !storing)}>Store</button
		>
		{#each letters as letter (letter)}
			<button
				class={['letter', calc.memory[letter] && 'filled', storing && 'target']}
				aria-label={storing ? `Store the answer in ${letter}` : letter}
				onclick={() => {
					if (storing) onstore(letter);
					else press(key(letter, letter, letter));
					storing = false;
				}}>{letter}</button
			>
		{/each}
		<button
			class="letter"
			aria-label="Equals sign, to write an equation"
			title="Equals sign, to write an equation in x"
			onclick={() => press(key('=', '=', '=', true))}>=</button
		>
	</div>

	<div class="functions">
		<button class="key shift" aria-pressed={shift} onclick={() => (shift = !shift)}>Shift</button>
		<button class="key" aria-label="Move left" onclick={() => oncommand('moveToPreviousChar')}
			>◂</button
		>
		<button class="key" aria-label="Move right" onclick={onright}>▸</button>
		{#each keys as [plain, shifted] (plain.name)}
			{@render face(shift && shifted ? shifted : plain, shift && shifted ? 'shifted' : '')}
		{/each}
	</div>

	<div class="digits">
		{#each digits.left.slice(0, 3) as key (key.label)}{@render face(key, 'digit')}{/each}
		<button class="key edit" aria-label="Delete" onclick={() => oncommand('deleteBackward')}
			>Del</button
		>
		<button class="key edit" aria-label="Clear" onclick={onclear}>AC</button>
		{#each digits.left.slice(3, 6) as key (key.label)}{@render face(key, 'digit')}{/each}
		{@render face(digits.times, 'operator')}
		{@render face(digits.divide, 'operator')}
		{#each digits.left.slice(6, 9) as key (key.label)}{@render face(key, 'digit')}{/each}
		{@render face(digits.plus, 'operator')}
		{@render face(digits.minus, 'operator')}
		{#each digits.left.slice(9) as key (key.label)}{@render face(key, 'digit')}{/each}
		{@render face(digits.power, '')}
		{@render face(digits.ans, '')}
		<button class="key equals" aria-label="Calculate" onclick={onequals}>=</button>
	</div>
</div>

<style>
	.keypad {
		display: grid;
		gap: 0.5rem;
		padding: 0.5rem;
		user-select: none;
		touch-action: manipulation;
	}
	.functions {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 0.25rem;
	}
	.digits {
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		gap: 0.25rem;
	}
	.letters {
		display: grid;
		grid-template-columns: 2fr repeat(9, 1fr);
		gap: 0.25rem;
	}
	.key {
		min-height: 2.125rem;
		border: 1px solid var(--color-rule);
		border-radius: 0.25rem;
		font-size: 1rem;
		line-height: 1;
	}
	.key :global(:is(sup, sub)) {
		font-size: 0.7em;
		line-height: 0;
	}
	.key:hover {
		border-color: var(--color-ink);
	}
	.key:active {
		background: var(--color-rule);
	}
	.digits .key {
		min-height: 2.75rem;
		font-size: 1.125rem;
	}
	.digit {
		background: var(--color-key);
		font-family: var(--font-main);
		font-size: 1.5rem !important;
	}
	.operator {
		font-family: var(--font-main);
		font-size: 1.5rem !important;
	}
	.edit {
		color: var(--color-red-pen);
	}
	.digits .equals {
		grid-column: 5;
		border-color: var(--color-ink);
		background: var(--color-ink);
		color: var(--color-pad);
		font-size: 1.5rem;
	}
	[aria-pressed='true'],
	.shifted {
		background: var(--color-highlight);
	}
	.letter {
		min-height: 1.75rem;
		border-radius: 0.25rem;
		font-family: var(--font-main);
		color: var(--color-pencil);
	}
	.letter:hover:not(:disabled) {
		color: var(--color-ink);
	}
	.letter:disabled {
		opacity: 0.6;
	}
	.filled {
		color: var(--color-ink);
		font-weight: bold;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.store {
		font-family: var(--font-sans);
	}
	.target {
		background: var(--color-highlight);
		color: var(--color-ink);
	}
	@media (min-width: 48rem) {
		.keypad {
			grid-template-columns: 6fr 5fr;
			gap: 1rem;
			padding: 1rem;
		}
		.letters {
			grid-column: 1 / -1;
		}
		.functions,
		.digits {
			gap: 0.375rem;
		}
		.functions .key {
			min-height: 2.5rem;
		}
		.digits .key {
			min-height: 3rem;
		}
	}
</style>
