<script lang="ts">
	import type { MathfieldElement } from 'mathlive';
	import { onMount } from 'svelte';

	type Props = {
		value?: string;
		label: string;
		/** `manual` when the page has its own keypad. */
		keyboard?: 'auto' | 'manual';
		class?: string;
		onready?: () => void;
		onkeydown?: (event: KeyboardEvent) => void;
	};
	let {
		value = $bindable(''),
		label,
		keyboard = 'auto',
		class: style = '',
		onready,
		onkeydown
	}: Props = $props();
	let field: MathfieldElement;
	let ready = $state(false);

	onMount(async () => {
		const { shortcuts } = await import('#lib/mathlive.ts');
		await customElements.whenDefined('math-field');
		if (!field) return;
		field.menuItems = [];
		field.inlineShortcuts = shortcuts;
		field.mathVirtualKeyboardPolicy = keyboard;
		field.smartFence = true;
		ready = true;
		onready?.();
	});

	$effect(() => {
		if (ready && field.value !== value) field.setValue(value, { silenceNotifications: true });
	});

	export function insert(latex: string) {
		field.insert(latex, { focus: true, selectionMode: 'placeholder' });
		value = field.value;
	}
	export function command(name: 'deleteBackward' | 'moveToPreviousChar' | 'selectAll') {
		field.focus();
		field.executeCommand(name);
	}
	/** To the next empty box if there is one, as on a Casio, or else one step. */
	export function moveRight() {
		field.focus();
		const boxes = field.value.includes('\\placeholder');
		field.executeCommand(boxes ? 'moveToNextPlaceholder' : 'moveToNextChar');
	}
	export function focus() {
		field.focus();
	}
</script>

<math-field
	bind:this={field}
	class={style}
	aria-label={label}
	oninput={() => (value = field.value)}
	onkeydowncapture={(event: KeyboardEvent) => {
		// not left to `input`, which MathLive sends too late for a quick Enter
		value = field.value;
		onkeydown?.(event);
	}}
></math-field>
