import { MathfieldElement, type VirtualKeyboardKeycap } from 'mathlive';

// app.css brings the fonts, so that they are bundled and work offline
MathfieldElement.fontsDirectory = null;
MathfieldElement.soundsDirectory = null;

const x = '#?';
const named = (name: string) => `\\operatorname{${name}}\\left(${x}\\right)`;

/** Names that turn into notation while typing. Letters the engine does not know stay out. */
export const shortcuts: Record<string, string> = {
	'*': '\\times',
	pi: '\\pi',
	e: '\\exponentialE',
	i: '\\imaginaryI',
	Ans: '\\operatorname{Ans}',
	ans: '\\operatorname{Ans}',
	sqrt: `\\sqrt{${x}}`,
	cbrt: `\\sqrt[3]{${x}}`,
	root: `\\sqrt[${x}]{${x}}`,
	log: '\\log',
	ln: '\\ln',
	exp: `\\exponentialE^{${x}}`,
	abs: `\\left|${x}\\right|`,
	int: `\\int_{${x}}^{${x}}${x}\\,\\mathrm{d}x`,
	diff: `\\frac{\\mathrm{d}}{\\mathrm{d}x}\\left(${x}\\right)_{x=${x}}`,
	sum: `\\sum_{x=${x}}^{${x}}\\left(${x}\\right)`,
	prod: `\\prod_{x=${x}}^{${x}}\\left(${x}\\right)`,
	arg: named('arg'),
	conj: named('conj'),
	nCr: '\\operatorname{nCr}\\left(#?,#?\\right)',
	nPr: '\\operatorname{nPr}\\left(#?,#?\\right)',
	gcd: '\\operatorname{gcd}\\left(#?,#?\\right)',
	lcm: '\\operatorname{lcm}\\left(#?,#?\\right)',
	dx: '\\,\\mathrm{d}x'
};
for (const name of ['sin', 'cos', 'tan', 'sinh', 'cosh', 'tanh']) {
	shortcuts[name] = '\\' + name;
	shortcuts['a' + name] = shortcuts['arc' + name] = `\\${name}^{-1}`;
}

const call = (name: string): Partial<VirtualKeyboardKeycap> => ({
	class: 'small',
	label: name,
	insert: `\\${name}\\left(#?\\right)`
});
const trig = (name: string) => ({
	...call(name),
	shift: {
		class: 'small',
		latex: `\\${name}^{-1}`,
		insert: `\\${name}^{-1}\\left(#?\\right)`
	}
});

/** For phones, on the pages without a keypad: only keys that the engine understands. */
window.mathVirtualKeyboard.editToolbar = 'none';
window.mathVirtualKeyboard.layouts = [
	{
		label: 'f(x)',
		rows: [
			['x', trig('sin'), trig('cos'), trig('tan'), '[7]', '[8]', '[9]', '[/]', '[backspace]'],
			[
				{ latex: '#@^2', insert: '#@^2' },
				{ latex: '#@^{#?}', insert: '#@^{#?}' },
				call('ln'),
				call('log'),
				...['[4]', '[5]', '[6]', '[*]', '[(]']
			],
			[
				{ latex: '\\sqrt{#0}', insert: '\\sqrt{#?}' },
				{ latex: '\\left|#0\\right|', insert: '\\left|#?\\right|' },
				{ latex: '\\pi', insert: '\\pi' },
				{ latex: '\\mathrm{e}', insert: '\\exponentialE' },
				...['[1]', '[2]', '[3]', '[-]', '[)]']
			],
			['[shift]', '=', '[left]', '[right]', '[0]', '[.]', '[+]', '[hide-keyboard]']
		]
	}
];
