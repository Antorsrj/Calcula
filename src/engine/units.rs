//! Conversões de unidade. O valor em X está na unidade de origem.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Length,
    Mass,
    Temperature,
    Time,
    Area,
    Volume,
    Speed,
}

impl Category {
    pub fn from_index(index: usize) -> Option<Self> {
        Some(match index {
            0 => Self::Length,
            1 => Self::Mass,
            2 => Self::Temperature,
            3 => Self::Time,
            4 => Self::Area,
            5 => Self::Volume,
            6 => Self::Speed,
            _ => return None,
        })
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Length => "Comprimento",
            Self::Mass => "Massa",
            Self::Temperature => "Temperatura",
            Self::Time => "Tempo",
            Self::Area => "Área",
            Self::Volume => "Volume",
            Self::Speed => "Velocidade",
        }
    }

    pub fn all() -> &'static [Category] {
        &[
            Self::Length,
            Self::Mass,
            Self::Temperature,
            Self::Time,
            Self::Area,
            Self::Volume,
            Self::Speed,
        ]
    }
}

struct Unit {
    label: &'static str,
    /// Quantas unidades-base cabem em uma destas. Ignorado na temperatura.
    to_base: f64,
}

fn table(cat: Category) -> &'static [Unit] {
    match cat {
        Category::Length => &[
            Unit {
                label: "m",
                to_base: 1.0,
            },
            Unit {
                label: "km",
                to_base: 1000.0,
            },
            Unit {
                label: "cm",
                to_base: 0.01,
            },
            Unit {
                label: "mm",
                to_base: 0.001,
            },
            Unit {
                label: "in",
                to_base: 0.0254,
            },
            Unit {
                label: "ft",
                to_base: 0.3048,
            },
            Unit {
                label: "yd",
                to_base: 0.9144,
            },
            Unit {
                label: "mi",
                to_base: 1609.344,
            },
        ],
        Category::Mass => &[
            Unit {
                label: "kg",
                to_base: 1.0,
            },
            Unit {
                label: "g",
                to_base: 0.001,
            },
            Unit {
                label: "mg",
                to_base: 1e-6,
            },
            Unit {
                label: "lb",
                to_base: 0.453_592_37,
            },
            Unit {
                label: "oz",
                to_base: 0.028_349_523_125,
            },
        ],
        Category::Temperature => &[
            Unit {
                label: "°C",
                to_base: 1.0,
            },
            Unit {
                label: "°F",
                to_base: 1.0,
            },
            Unit {
                label: "K",
                to_base: 1.0,
            },
        ],
        Category::Time => &[
            Unit {
                label: "s",
                to_base: 1.0,
            },
            Unit {
                label: "min",
                to_base: 60.0,
            },
            Unit {
                label: "h",
                to_base: 3600.0,
            },
            Unit {
                label: "d",
                to_base: 86_400.0,
            },
        ],
        Category::Area => &[
            Unit {
                label: "m²",
                to_base: 1.0,
            },
            Unit {
                label: "km²",
                to_base: 1_000_000.0,
            },
            Unit {
                label: "cm²",
                to_base: 0.0001,
            },
            Unit {
                label: "ha",
                to_base: 10_000.0,
            },
            Unit {
                label: "ft²",
                to_base: 0.092_903_04,
            },
        ],
        Category::Volume => &[
            Unit {
                label: "m³",
                to_base: 1.0,
            },
            Unit {
                label: "L",
                to_base: 0.001,
            },
            Unit {
                label: "mL",
                to_base: 1e-6,
            },
            Unit {
                label: "gal",
                to_base: 0.003_785_411_784,
            },
        ],
        Category::Speed => &[
            Unit {
                label: "m/s",
                to_base: 1.0,
            },
            Unit {
                label: "km/h",
                to_base: 1.0 / 3.6,
            },
            Unit {
                label: "mph",
                to_base: 0.447_04,
            },
            Unit {
                label: "kn",
                to_base: 1852.0 / 3600.0,
            },
        ],
    }
}

pub fn unit_labels(cat: Category) -> Vec<&'static str> {
    table(cat).iter().map(|u| u.label).collect()
}

pub fn convert(cat: Category, from: usize, to: usize, value: f64) -> Option<f64> {
    let units = table(cat);
    if from >= units.len() || to >= units.len() || !value.is_finite() {
        return None;
    }
    let result = if cat == Category::Temperature {
        from_kelvin(to, to_kelvin(from, value))
    } else {
        value * units[from].to_base / units[to].to_base
    };
    result.is_finite().then_some(result)
}

fn to_kelvin(index: usize, value: f64) -> f64 {
    match index {
        0 => value + 273.15,
        1 => (value - 32.0) * 5.0 / 9.0 + 273.15,
        _ => value,
    }
}

fn from_kelvin(index: usize, kelvin: f64) -> f64 {
    match index {
        0 => kelvin - 273.15,
        1 => (kelvin - 273.15) * 9.0 / 5.0 + 32.0,
        _ => kelvin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_and_temperature() {
        let km = convert(Category::Length, 1, 0, 1.5).unwrap();
        assert!((km - 1500.0).abs() < 1e-9);
        let f = convert(Category::Temperature, 0, 1, 100.0).unwrap();
        assert!((f - 212.0).abs() < 1e-9);
        let c = convert(Category::Temperature, 2, 0, 0.0).unwrap();
        assert!((c - (-273.15)).abs() < 1e-9);
    }
}
