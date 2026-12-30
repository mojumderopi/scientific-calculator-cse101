import init, { AngleMode, Calculator, type Answer, type QuickAnswer } from '#lib/engine/calc_core.js';

/** A result in a form that can be stored. */
export type Shown = Pick<Answer, 'decimal' | 'exact' | 'latex' | 'polar' | 'saved'>;
export type Result = Pick<QuickAnswer, 'kind' | 'unit' | 'complete'> & { answers: Shown[] };
export type Entry = { input: string; result: Result };
export type Outcome<T> = { value?: T; error?: { message: string; position?: number } };

const STORAGE = 'calculator';
const HISTORY_LENGTH = 100;

export const angles = [
	{ mode: AngleMode.Deg, name: 'Deg', title: 'Degrees' },
	{ mode: AngleMode.Rad, name: 'Rad', title: 'Radians' },
	{ mode: AngleMode.Grad, name: 'Grad', title: 'Gradians' }
];

class Calc {
	ready = $state(false);
	angle = $state(AngleMode.Deg);
	/** Shows decimals first instead of exact values (S⇔D). */
	decimal = $state(false);
	/** `saved` values of Ans and the variables. */
	memory = $state<Record<string, string>>({});
	history = $state.raw<Entry[]>([]);
	/** LaTeX that another page sends to the calculator. */
	pending = '';
	#engine?: Calculator;

	async load() {
		await init();
		this.#engine = new Calculator();
		try {
			const saved = JSON.parse(localStorage.getItem(STORAGE) ?? '{}');
			this.angle = AngleMode[saved.angle] ? saved.angle : AngleMode.Deg;
			this.decimal = saved.decimal === true;
			for (const [name, value] of Object.entries<string>(saved.memory ?? {})) {
				this.#engine.set(name, value);
				this.memory[name] = value;
			}
			if (Array.isArray(saved.history)) this.history = saved.history;
		} catch {
			// unreadable storage: start empty
		}
		this.ready = true;
	}

	save() {
		const { angle, decimal, memory, history } = this;
		const text = JSON.stringify({ angle, decimal, memory, history });
		try {
			if (this.ready) localStorage.setItem(STORAGE, text);
		} catch {
			// storage is full or turned off: everything still works until the page closes
		}
	}

	/** Runs a calculation with the current settings; it reruns by itself inside `$derived`. */
	run<T>(work: (engine: Calculator) => T, complex = false): Outcome<T> {
		if (!this.ready || !this.#engine) return {};
		try {
			this.#engine.setMode(this.angle, complex);
			for (const name in this.memory) this.#engine.set(name, this.memory[name]);
			return { value: work(this.#engine) };
		} catch (error) {
			return { error: error as Error };
		}
	}

	remember(entry: Entry) {
		this.history = [...this.history, entry].slice(-HISTORY_LENGTH);
		if (entry.result.answers.length === 1) this.memory.Ans = entry.result.answers[0].saved;
	}
}

export const calc = new Calc();

export function shown({ decimal, exact, latex, polar, saved }: Answer): Shown {
	return { decimal, exact, latex, polar, saved };
}

/** `1.5e-7` as LaTeX. */
export function decimalLatex(decimal: string): string {
	return decimal.replace(/e(-?\d+)/g, '\\times10^{$1}').replace('∠', '\\angle ');
}
