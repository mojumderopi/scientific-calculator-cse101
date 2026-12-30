/** Turns the LaTeX of a MathLive field into the text the engine reads. */

const FUNCTIONS: Record<string, string> = {
	arcsin: 'asin',
	arccos: 'acos',
	arctan: 'atan',
	arsinh: 'asinh',
	arcosh: 'acosh',
	artanh: 'atanh',
	arcsinh: 'asinh',
	arccosh: 'acosh',
	arctanh: 'atanh',
	lg: 'log'
};
for (const name of [
	...['sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'sinh', 'cosh', 'tanh', 'asinh', 'acosh'],
	...['atanh', 'log', 'ln', 'abs', 'arg', 'conj', 'nCr', 'nPr', 'gcd', 'lcm']
]) {
	FUNCTIONS[name] = name;
}

const SYMBOLS: Record<string, string> = {
	'\\cdot': '*',
	'\\times': '*',
	'\\ast': '*',
	'\\div': '/',
	'\\pi': 'π',
	'\\exponentialE': ' e ',
	'\\imaginaryI': ' i ',
	'\\differentialD': 'd',
	'\\angle': '∠',
	'\\%': '%',
	'\\lbrack': '(',
	'\\rbrack': ')',
	'\\lparen': '(',
	'\\rparen': ')',
	'[': '(',
	']': ')',
	'−': '-'
};
for (const space of [',', '!', ';', ':', ' ', 'quad', 'qquad', 'displaystyle', 'limits', 'mathstrut']) {
	SYMBOLS['\\' + space] = '';
}

const BARS = ['|', '\\vert', '\\lvert', '\\rvert', '\\mid'];
/** Where the argument of `sin x` or the body of a sum stops. */
const ENDS = ['+', '-', '−', '=', ',', ')', '}', '\\right', '\\mright', '\\rparen', ...BARS];
const TIMES = ['*', '/', '\\cdot', '\\times', '\\ast', '\\div'];

export function toExpression(latex: string): string {
	const tokens = latex.match(/\\[a-zA-Z]+|\\.|\S/g) ?? [];
	let at = 0;

	function until(stop: (token: string) => boolean): string {
		let out = '';
		while (at < tokens.length && !stop(tokens[at])) out += next();
		return out;
	}

	/** `{…}`, or the single symbol that stands for it, as in `\frac12`. */
	function argument(): string {
		let inner;
		if (tokens[at] === '{') {
			at++;
			inner = until((token) => token === '}');
			at++;
		} else {
			inner = at < tokens.length ? next() : '';
		}
		if (!inner.trim()) throw new Error('Fill in the empty box');
		return inner;
	}

	/** The letters of `\operatorname{…}`, which MathLive also writes as `\operatorname{\mathrm{…}}`. */
	function name(): string {
		let letters = '';
		let depth = 0;
		do {
			const token = tokens[at++] ?? '}';
			if (token === '{') depth++;
			else if (token === '}') depth--;
			else if (/^[a-z]$/i.test(token)) letters += token;
		} while (depth > 0);
		return letters;
	}

	function limits(): { low?: string; high?: string } {
		const found: { low?: string; high?: string } = {};
		while (tokens[at] === '_' || tokens[at] === '^') {
			found[tokens[at++] === '_' ? 'low' : 'high'] = argument();
		}
		return found;
	}

	const opens = () => ['(', '\\left', '\\mleft', '\\lparen', '['].includes(tokens[at]);

	/** `f(…)`, also written `f^2(…)`, `f^{-1}(…)`, `log_b(…)` or `f x`. */
	function call(name: string): string {
		const { low, high } = limits();
		if (low !== undefined && name !== 'log') throw new Error(`${name} cannot have an index`);
		let power = high;
		if (power?.replace(/\s/g, '') === '-1' && /^(sin|cos|tan)h?$/.test(name)) {
			name = 'a' + name;
			power = undefined;
		}
		const inner = opens()
			? next()
			: `(${until((token) => ENDS.includes(token) || TIMES.includes(token) || isFunction(token))})`;
		if (/^\(\s*\)$/.test(inner)) throw new Error('Fill in the empty box');
		const applied = ` ${name}${low === undefined ? inner : `(${low},${inner})`}`;
		return power === undefined ? applied : `(${applied})^(${power})`;
	}

	function isFunction(token: string): boolean {
		return token.slice(1) in FUNCTIONS || token === '\\operatorname';
	}

	function series(name: string): string {
		const { low, high } = limits();
		if (low === undefined || high === undefined) throw new Error('Fill in the empty box');
		const start = low.match(/^\s*x\s*=(.+)$/);
		if (!start) throw new Error('Write the start below the sign as x = 1');
		const body = until((token) => ENDS.includes(token));
		if (!body.trim()) throw new Error('Fill in the empty box');
		return ` ${name}(${body},${start[1]},${high})`;
	}

	function fraction(): string {
		const top = argument();
		const bottom = argument();
		if (top.trim() !== 'd' || bottom.replace(/\s/g, '') !== 'dx') return `((${top})/(${bottom}))`;
		const body = opens() ? next() : '';
		const point = limits().low?.match(/^\s*x\s*=(.+)$/);
		if (!body || !point) throw new Error('Write a derivative as d/dx(…) with x = … after it');
		return ` diff(${body},${point[1]})`;
	}

	function next(): string {
		const token = tokens[at++];
		if (token === '{') {
			const inner = until((token) => token === '}');
			at++;
			return inner && `(${inner})`;
		}
		if (token === '^') return `^(${argument()})`;
		if (token === '\\sqrt') {
			if (tokens[at] !== '[') return ` sqrt(${argument()})`;
			at++;
			const degree = until((token) => token === ']');
			at++;
			if (!degree.trim()) throw new Error('Fill in the empty box');
			return ` root(${degree},${argument()})`;
		}
		if (/^\\[dt]?frac$/.test(token)) return fraction();
		if (/^\\[dt]?binom$/.test(token)) return ` nCr(${argument()},${argument()})`;
		if (token === '\\left' || token === '\\mleft') {
			const open = tokens[at++];
			const inner = until((token) => token === '\\right' || token === '\\mright');
			at += 2;
			return `${BARS.includes(open) ? ' abs' : ''}(${inner})`;
		}
		if (token === '(') {
			const inner = until((token) => token === ')');
			at++;
			return `(${inner})`;
		}
		if (BARS.includes(token)) {
			const inner = until((token) => BARS.includes(token));
			at++;
			return ` abs(${inner})`;
		}
		if (token === '\\int') {
			const { low, high } = limits();
			if (low === undefined || high === undefined) throw new Error('Fill in the empty box');
			const body = until((token) => /^(d|\\differentialD|\\mathrm|\\operatorname)$/.test(token) && isDx());
			if (at >= tokens.length) throw new Error('End the integral with dx');
			next();
			next();
			return ` int(${body.trim() || '1'},${low},${high})`;
		}
		if (token === '\\sum') return series('sum');
		if (token === '\\prod') return series('prod');
		if (token === '\\exp') return ` e ^${opens() ? next() : `(${argument()})`}`;
		if (token === '\\placeholder') throw new Error('Fill in the empty box');
		if (['\\operatorname', '\\mathrm', '\\text', '\\mathit', '\\mathbf'].includes(token)) {
			const word = name();
			if (word in FUNCTIONS) return call(FUNCTIONS[word]);
			return word === 'd' ? 'd' : ` ${word} `;
		}
		if (token in SYMBOLS) return SYMBOLS[token];
		if (token.slice(1) in FUNCTIONS) return call(FUNCTIONS[token.slice(1)]);
		if (/^[a-z]$/i.test(token)) return token === 'd' ? 'd' : ` ${token} `;
		if (/^[\d.+\-*/!%,=∠√π]$/.test(token)) return token;
		throw new Error(`${token} cannot be used here`);
	}

	/** Whether the `d` at the current position is followed by `x`. */
	function isDx(): boolean {
		const start = at;
		try {
			return next() === 'd' && at < tokens.length && next().trim() === 'x';
		} catch {
			return false;
		} finally {
			at = start;
		}
	}

	return until(() => false)
		.replace(/\s+/g, ' ')
		.trim();
}
