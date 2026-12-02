//! Constantes físicas empurradas para a pilha por CNST.

pub struct Constant {
    pub symbol: &'static str,
    pub name: &'static str,
    pub value: f64,
}

pub const LIST: &[Constant] = &[
    Constant {
        symbol: "c",
        name: "velocidade da luz",
        value: 299_792_458.0,
    },
    Constant {
        symbol: "G",
        name: "constante gravitacional",
        value: 6.674_30e-11,
    },
    Constant {
        symbol: "h",
        name: "constante de Planck",
        value: 6.626_070_15e-34,
    },
    Constant {
        symbol: "k",
        name: "constante de Boltzmann",
        value: 1.380_649e-23,
    },
    Constant {
        symbol: "Nₐ",
        name: "constante de Avogadro",
        value: 6.022_140_76e23,
    },
    Constant {
        symbol: "g",
        name: "gravidade padrão",
        value: 9.806_65,
    },
    Constant {
        symbol: "mₑ",
        name: "massa do elétron",
        value: 9.109_383_701_5e-31,
    },
    Constant {
        symbol: "mₚ",
        name: "massa do próton",
        value: 1.672_621_923_69e-27,
    },
    Constant {
        symbol: "ε₀",
        name: "permissividade do vácuo",
        value: 8.854_187_812_8e-12,
    },
    Constant {
        symbol: "μ₀",
        name: "permeabilidade do vácuo",
        value: 1.256_637_062_12e-6,
    },
    Constant {
        symbol: "e",
        name: "carga elementar",
        value: 1.602_176_634e-19,
    },
    Constant {
        symbol: "R",
        name: "constante dos gases",
        value: 8.314_462_618,
    },
];
