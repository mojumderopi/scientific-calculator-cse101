import { readFileSync } from 'node:fs';
import { AngleMode, Calculator, initSync } from '#lib/engine/calc_core.js';
import { expect, test } from 'vitest';
import { toExpression } from './latex.ts';

initSync({ module: readFileSync(new URL('./engine/calc_core_bg.wasm', import.meta.url)) });
const calculator = new Calculator();
calculator.setMode(AngleMode.Deg, true);
calculator.set('Ans', '4;0');
calculator.set('A', '3;0');

test.each([
	['1+2\\cdot3', '7'],
	['0.1+0.2', '3/10'],
	['\\frac{1}{2}+\\frac13', '5/6'],
	['\\frac{1+2}{3\\pi}', '1/π'],
	['2\\sqrt{2}+\\sqrt[3]{27}', '3+2√2'],
	['2^{10}+2^3', '1032'],
	['-3^2', '-9'],
	['\\sin\\left(30\\right)', '1/2'],
	['\\sin(30)^2', '1/4'],
	['\\sin^2\\left(30\\right)', '1/4'],
	['\\sin^{-1}\\left(\\frac12\\right)', '30'],
	['\\arcsin(0.5)', '30'],
	['\\sin30\\cos60', '1/4'],
	['\\sin30+1', '3/2'],
	['2\\sin30\\cdot4', '4'],
	['\\log_{2}\\left(8\\right)', '3'],
	['\\log_28', '3'],
	['\\log\\left(1000\\right)', '3'],
	['\\ln\\left(\\exponentialE^2\\right)', '2'],
	['2e^{0}', '2'],
	['1.5\\times10^{-3}', '3/2000'],
	['\\left|-5\\right|+|2|', '7'],
	['\\left\\vert -5\\right\\vert', '5'],
	['\\left|3+4\\imaginaryI\\right|', '5'],
	['\\left(1+i\\right)^2', '2i'],
	['2\\angle90', '2i'],
	['5!+50\\%', '241/2'],
	['\\binom{5}{2}', '10'],
	['\\operatorname{nPr}\\left(5,2\\right)', '20'],
	['\\operatorname{\\mathrm{nCr}}\\left(5,2\\right)', '10'],
	['\\gcd\\left(12,18\\right)+\\operatorname{lcm}\\left(4,6\\right)', '18'],
	['\\int_0^1x^2\\,\\mathrm{d}x\\cdot3', '1'],
	['\\int_{0}^{2}3\\,dx', '6'],
	['\\int_{0}^{2}\\differentialD x', '2'],
	['\\int_0^2\\int_0^1x\\,\\mathrm{d}x\\,\\mathrm{d}x', '1'],
	['\\sum_{x=1}^{10}x^2+1', '386'],
	['\\sum_{x=1}^{3}\\left(x+1\\right)', '9'],
	['\\prod_{x=1}^{5}x', '120'],
	['\\frac{\\mathrm{d}}{\\mathrm{d}x}\\left(x^2\\right)_{x=3}+1', '7'],
	['\\operatorname{Ans}+1', '5'],
	['\\mathrm{Ans}^2', '16'],
	['2A', '6'],
	['4\\div2\\times3', '6'],
	['{2}{3}', '6']
])('%s', (latex, expected) => {
	const answer = calculator.evaluate(toExpression(latex), false);
	expect(answer.exact ?? answer.decimal).toBe(expected);
});

test('equations keep their equals sign', () => {
	const roots = calculator.quick(toExpression('x^2-5x+6=0'), false).answers;
	expect(roots.map((root) => root.decimal)).toEqual(['2', '3']);
});

test.each([
	['\\frac{1}{\\placeholder{}}', 'empty box'],
	['\\frac{}{2}', 'empty box'],
	['\\sqrt{}', 'empty box'],
	['\\sin\\left(\\right)', 'empty box'],
	['\\int_0^1x^2', 'dx'],
	['\\sum_{n=1}^3n', 'x = 1'],
	['\\alpha+1', 'cannot be used']
])('%s is explained', (latex, message) => {
	expect(() => toExpression(latex)).toThrow(message);
});

test('half-typed input never hangs', () => {
	const whole =
		'\\frac{\\mathrm{d}}{\\mathrm{d}x}\\left(\\int_{0}^{1}\\sqrt[3]{x}\\,\\mathrm{d}x\\right)_{x=1}+\\sin^{-1}|x|';
	for (let end = 0; end <= whole.length; end++) {
		try {
			toExpression(whole.slice(0, end));
		} catch (error) {
			expect(error).toBeInstanceOf(Error);
		}
	}
});
