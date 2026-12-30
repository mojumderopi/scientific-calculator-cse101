/** Built as the desktop or Android app, which has no use for a download page or links out of its window. */
export const inApp = !!import.meta.env.TAURI_ENV_PLATFORM;

/** Every page, in the order of the menu. `group` numbers separate them with a line. */
export const tools = [
	{
		path: '/',
		group: 0,
		name: 'Calculator',
		title: 'Scientific calculator',
		description:
			'A free online scientific calculator with textbook input, exact fractions, roots and π, degrees or radians, and history. No sign-up, and it works offline.'
	},
	{
		path: '/complex',
		group: 0,
		name: 'Complex numbers',
		title: 'Complex number calculator',
		description:
			'Calculate with complex numbers in a + bi or polar form r∠θ. Powers, roots, argument and conjugate, with exact answers.'
	},
	{
		path: '/quadratic-solver',
		group: 1,
		name: 'Quadratic and polynomial',
		title: 'Quadratic equation solver',
		description:
			'Solve quadratic, cubic and quartic equations from their coefficients. Gives every real and complex root, exact where possible.'
	},
	{
		path: '/simultaneous-equations',
		group: 1,
		name: 'Simultaneous equations',
		title: 'Simultaneous equation solver',
		description:
			'Solve systems of 2, 3 or 4 linear equations. Enter the coefficients and get exact fractions for each unknown.'
	},
	{
		path: '/equation-solver',
		group: 1,
		name: 'Equation solver',
		title: 'Equation solver',
		description:
			'Solve any equation in x numerically, such as cos(x) = x, like the SOLVE key on a scientific calculator.'
	},
	{
		path: '/matrix',
		group: 2,
		name: 'Matrix',
		title: 'Matrix calculator',
		description:
			'Matrix determinant, inverse, transpose, row reduction, addition and multiplication up to 4×4, with exact fractions.'
	},
	{
		path: '/vector',
		group: 2,
		name: 'Vector',
		title: 'Vector calculator',
		description:
			'Dot product, cross product, magnitude and the angle between two vectors in 2 or 3 dimensions.'
	},
	{
		path: '/integral',
		group: 3,
		name: 'Integral',
		title: 'Definite integral calculator',
		description:
			'Calculate a definite integral numerically between two limits, to about 14 digits.'
	},
	{
		path: '/derivative',
		group: 3,
		name: 'Derivative',
		title: 'Derivative at a point calculator',
		description: 'Find the slope of a function at a point, d/dx of f(x) at x = a.'
	},
	{
		path: '/table',
		group: 3,
		name: 'Function table',
		title: 'Function table calculator',
		description: 'Make a table of values for f(x) from a start, an end and a step.'
	},
	{
		path: '/statistics',
		group: 4,
		name: 'Statistics',
		title: 'Statistics and regression calculator',
		description:
			'Mean, standard deviation, variance, median and quartiles of a list of numbers, with linear and quadratic regression.'
	},
	{
		path: '/distributions',
		group: 4,
		name: 'Distributions',
		title: 'Normal, binomial and Poisson calculator',
		description:
			'Probabilities for the normal, binomial and Poisson distributions, and the inverse normal.'
	},
	{
		path: '/base-n',
		group: 5,
		name: 'Base-N',
		title: 'Binary, octal and hex calculator',
		description:
			'Convert between binary, octal, decimal and hexadecimal, with and, or, xor, not and shifts on 32-bit numbers.'
	},
	{
		path: '/unit-converter',
		group: 5,
		name: 'Unit converter',
		title: 'Unit converter',
		description:
			'Convert length, mass, temperature, pressure, energy and other engineering units.'
	},
	{
		path: '/constants',
		group: 5,
		name: 'Constants',
		title: 'Scientific constants',
		description:
			'Physical constants with units, from the 2022 CODATA values published by NIST. Copy one or put it in a calculation.'
	},
	{
		path: '/download',
		group: 6,
		name: 'Download',
		title: 'Download the calculator',
		description:
			'Get the scientific calculator as an app for Windows, macOS, Linux and Android, or install it from your browser.'
	}
] as const;
