export type Constant = {
	group: string;
	name: string;
	symbol: string;
	value: string;
	/** With powers written as `s^-2`. */
	unit: string;
	/** Exact by definition, not measured or cut off. */
	exact: boolean;
};

/** 2022 CODATA values, from https://physics.nist.gov/cuu/Constants/ */
export const constants: Constant[] = [
	{ group: "Universal and chemical", name: "Speed of light", symbol: "c", value: "299792458", unit: "m s^-1", exact: true },
	{ group: "Universal and chemical", name: "Planck constant", symbol: "h", value: "6.62607015e-34", unit: "J Hz^-1", exact: true },
	{ group: "Universal and chemical", name: "Reduced Planck constant", symbol: "ħ", value: "1.054571817e-34", unit: "J s", exact: false },
	{ group: "Universal and chemical", name: "Elementary charge", symbol: "e", value: "1.602176634e-19", unit: "C", exact: true },
	{ group: "Universal and chemical", name: "Gravitational constant", symbol: "G", value: "6.67430e-11", unit: "m^3 kg^-1 s^-2", exact: false },
	{ group: "Universal and chemical", name: "Standard gravity", symbol: "g", value: "9.80665", unit: "m s^-2", exact: true },
	{ group: "Universal and chemical", name: "Boltzmann constant", symbol: "k", value: "1.380649e-23", unit: "J K^-1", exact: true },
	{ group: "Universal and chemical", name: "Avogadro constant", symbol: "Nₐ", value: "6.02214076e23", unit: "mol^-1", exact: true },
	{ group: "Universal and chemical", name: "Gas constant", symbol: "R", value: "8.314462618", unit: "J mol^-1 K^-1", exact: false },
	{ group: "Universal and chemical", name: "Faraday constant", symbol: "F", value: "96485.33212", unit: "C mol^-1", exact: false },
	{ group: "Universal and chemical", name: "Stefan–Boltzmann constant", symbol: "σ", value: "5.670374419e-8", unit: "W m^-2 K^-4", exact: false },
	{ group: "Universal and chemical", name: "Wien displacement constant", symbol: "b", value: "2.897771955e-3", unit: "m K", exact: false },
	{ group: "Universal and chemical", name: "Standard atmosphere", symbol: "atm", value: "101325", unit: "Pa", exact: true },
	{ group: "Universal and chemical", name: "Molar volume of ideal gas (0 °C, 1 atm)", symbol: "Vₘ", value: "22.41396954e-3", unit: "m^3 mol^-1", exact: false },
	{ group: "Universal and chemical", name: "Loschmidt constant", symbol: "n₀", value: "2.686780111e25", unit: "m^-3", exact: false },
	{ group: "Particles", name: "Electron mass", symbol: "mₑ", value: "9.1093837139e-31", unit: "kg", exact: false },
	{ group: "Particles", name: "Proton mass", symbol: "mₚ", value: "1.67262192595e-27", unit: "kg", exact: false },
	{ group: "Particles", name: "Neutron mass", symbol: "mₙ", value: "1.67492750056e-27", unit: "kg", exact: false },
	{ group: "Particles", name: "Muon mass", symbol: "mμ", value: "1.883531627e-28", unit: "kg", exact: false },
	{ group: "Particles", name: "Atomic mass unit", symbol: "u", value: "1.66053906892e-27", unit: "kg", exact: false },
	{ group: "Particles", name: "Electronvolt", symbol: "eV", value: "1.602176634e-19", unit: "J", exact: true },
	{ group: "Electromagnetic", name: "Vacuum permittivity", symbol: "ε₀", value: "8.8541878188e-12", unit: "F m^-1", exact: false },
	{ group: "Electromagnetic", name: "Vacuum permeability", symbol: "μ₀", value: "1.25663706127e-6", unit: "N A^-2", exact: false },
	{ group: "Electromagnetic", name: "Impedance of vacuum", symbol: "Z₀", value: "376.730313412", unit: "Ω", exact: false },
	{ group: "Atomic", name: "Fine-structure constant", symbol: "α", value: "7.2973525643e-3", unit: "", exact: false },
	{ group: "Atomic", name: "Rydberg constant", symbol: "R∞", value: "10973731.568157", unit: "m^-1", exact: false },
	{ group: "Atomic", name: "Bohr radius", symbol: "a₀", value: "5.29177210544e-11", unit: "m", exact: false },
	{ group: "Atomic", name: "Classical electron radius", symbol: "rₑ", value: "2.8179403205e-15", unit: "m", exact: false },
	{ group: "Atomic", name: "Compton wavelength", symbol: "λ", value: "2.42631023538e-12", unit: "m", exact: false },
	{ group: "Atomic", name: "Hartree energy", symbol: "Eₕ", value: "4.3597447222060e-18", unit: "J", exact: false },
	{ group: "Magnetic and quantum", name: "Bohr magneton", symbol: "μB", value: "9.2740100657e-24", unit: "J T^-1", exact: false },
	{ group: "Magnetic and quantum", name: "Nuclear magneton", symbol: "μN", value: "5.0507837393e-27", unit: "J T^-1", exact: false },
	{ group: "Magnetic and quantum", name: "Electron magnetic moment", symbol: "μₑ", value: "-9.2847646917e-24", unit: "J T^-1", exact: false },
	{ group: "Magnetic and quantum", name: "Proton magnetic moment", symbol: "μₚ", value: "1.41060679545e-26", unit: "J T^-1", exact: false },
	{ group: "Magnetic and quantum", name: "Electron gyromagnetic ratio", symbol: "γₑ", value: "1.76085962784e11", unit: "s^-1 T^-1", exact: false },
	{ group: "Magnetic and quantum", name: "Magnetic flux quantum", symbol: "Φ₀", value: "2.067833848e-15", unit: "Wb", exact: false },
	{ group: "Magnetic and quantum", name: "Conductance quantum", symbol: "G₀", value: "7.748091729e-5", unit: "S", exact: false },
	{ group: "Magnetic and quantum", name: "von Klitzing constant", symbol: "RK", value: "25812.80745", unit: "Ω", exact: false },
	{ group: "Magnetic and quantum", name: "Josephson constant", symbol: "KJ", value: "483597.8484e9", unit: "Hz V^-1", exact: false },
	{ group: "Planck units", name: "Planck length", symbol: "lP", value: "1.616255e-35", unit: "m", exact: false },
	{ group: "Planck units", name: "Planck mass", symbol: "mP", value: "2.176434e-8", unit: "kg", exact: false },
	{ group: "Planck units", name: "Planck time", symbol: "tP", value: "5.391247e-44", unit: "s", exact: false }
];
