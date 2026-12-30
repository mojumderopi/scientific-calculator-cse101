<script lang="ts">
	import Answer from '#lib/Answer.svelte';
	import { calc, shown, type Outcome, type Result } from '#lib/calc.svelte.ts';
	import Keypad, { type Key } from '#lib/Keypad.svelte';
	import { toExpression } from '#lib/latex.ts';
	import MathInput from '#lib/MathInput.svelte';
	import RadiansNote from '#lib/RadiansNote.svelte';
	import { tick } from 'svelte';

	let { complex = false }: { complex?: boolean } = $props();
	let input = $state('');
	let field: MathInput;
	/** What `=` gave, until the input changes. */
	let final = $state.raw<{ input: string; outcome: Outcome<Result> }>();
	let note = $state('');

	const done = $derived(final?.input === input ? final : undefined);
	const live = $derived(input ? calculate(true) : {});
	const outcome = $derived(done?.outcome ?? live);
	/** The newest line is still shown below, in its box. */
	const history = $derived(done?.outcome.value ? calc.history.slice(0, -1) : calc.history);

	function calculate(preview: boolean): Outcome<Result> {
		return calc.run((engine) => {
			const { kind, unit, complete, answers } = engine.quick(toExpression(input), preview);
			return { kind, unit, complete, answers: answers.map(shown) };
		}, complex);
	}

	function equals() {
		if (!input) return;
		const outcome = calculate(false);
		note = '';
		final = { input, outcome };
		if (!outcome.value) return;
		calc.remember({ input, result: outcome.value });
		field.command('selectAll');
	}

	/** After a result, `+ 1` continues from Ans and anything else starts afresh. */
	function startNext(continues: boolean) {
		note = '';
		if (done?.outcome.value) input = continues ? '\\operatorname{Ans}' : '';
		return tick();
	}

	async function press(key: Key) {
		await startNext(key.after ?? false);
		field.insert(key.insert);
	}

	function type(event: KeyboardEvent) {
		if (event.ctrlKey || event.metaKey || event.altKey) return;
		if (event.key === 'Enter' || (event.key === '=' && !/x/.test(input.replace(/\\\w+/g, '')))) {
			event.preventDefault();
			event.stopPropagation();
			equals();
		} else if (event.key === 'Escape') {
			event.stopPropagation();
			clear();
		} else if (event.key === 'ArrowUp' && !input) {
			input = calc.history.at(-1)?.input ?? '';
		} else if (done?.outcome.value && /^[+\-*/^!%]$/.test(event.key)) {
			event.preventDefault();
			event.stopPropagation();
			const insert = { '*': '\\times', '/': '\\frac{#@}{#?}', '^': '#@^{#?}', '%': '\\%' };
			press({ label: '', name: '', after: true, insert: insert[event.key as '*'] ?? event.key });
		}
	}

	function clear() {
		input = '';
		note = '';
		final = undefined;
		field.focus();
	}

	function store(letter: string) {
		calc.memory[letter] = calc.memory.Ans;
		note = `Stored the last answer in ${letter}`;
	}

	function ready() {
		if (calc.pending) {
			field.insert(calc.pending);
			calc.pending = '';
		}
		// a phone would scroll to the field and hide the top of the page
		if (matchMedia('(pointer: fine)').matches) field.focus();
	}
</script>

<div class="calculator">
	<div class="sheet">
		<div class="history">
			<div>
				{#if history.length}
					<button class="choice float-right" onclick={() => (calc.history = [])}
						>Clear history</button
					>
				{/if}
				{#each history as entry, i (i)}
					<div class="line">
						<button
							class="min-w-0 overflow-hidden text-left"
							title="Use this calculation again"
							aria-label="Use calculation {i + 1} again"
							onclick={() => {
								input = entry.input;
								field.focus();
							}}><math-span>{entry.input}</math-span></button
						>
						<div class="ml-auto flex flex-wrap justify-end gap-x-6">
							{#each entry.result.answers as answer, i (i)}
								<Answer
									{answer}
									before={entry.result.kind === 'roots' ? 'x=' : ''}
									unit={entry.result.unit}
									brief
								/>
							{/each}
						</div>
					</div>
				{/each}
			</div>
		</div>

		<div class="current">
			<MathInput
				bind:this={field}
				bind:value={input}
				label="Calculation"
				keyboard="manual"
				class="no-keyboard block w-full rounded-sm border border-rule text-3xl"
				onready={ready}
				onkeydown={type}
			/>
			{#if /\\int|\\mathrm\{d\}/.test(input)}<RadiansNote f={input} />{/if}
			<div class={['result', !done && 'text-pencil']} aria-live={done ? 'polite' : 'off'}>
				{#if outcome.value}
					{#each outcome.value.answers as answer, i (i)}
						<Answer
							{answer}
							before={outcome.value.kind === 'roots' ? 'x=' : ''}
							unit={outcome.value.unit}
							boxed={!!done}
						/>
					{/each}
				{/if}
				{#if done?.outcome.error}
					<p class="text-red-pen">{done.outcome.error.message}</p>
				{:else if outcome.value && !outcome.value.complete}
					<p class="basis-full text-right text-pencil">There may be more solutions</p>
				{:else if note}
					<p class="text-pencil" role="status">{note}</p>
				{/if}
			</div>
		</div>
	</div>

	<Keypad
		{complex}
		onkey={press}
		onstore={store}
		oncommand={(command) => field.command(command)}
		onright={() => field.moveRight()}
		onclear={clear}
		onequals={equals}
	/>
</div>

<style>
	.calculator {
		display: flex;
		flex-direction: column;
		height: 100%;
		min-height: 34rem;
	}
	.sheet {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
		border-bottom: 1px solid var(--color-rule);
	}
	/* reversed, so that it starts and stays at the newest line */
	.history {
		display: flex;
		flex: 1;
		flex-direction: column-reverse;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
	}
	.line {
		display: flex;
		align-items: center;
		gap: 1rem;
		clear: both;
		padding: 0.375rem 1rem;
		border-bottom: 1px dashed var(--color-rule);
		font-size: 1.25rem;
	}
	.current {
		padding: 0.5rem 1rem 0.75rem;
	}
	.result {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.5rem 1.5rem;
		min-height: 5.25rem;
		padding-top: 0.5rem;
	}
</style>
