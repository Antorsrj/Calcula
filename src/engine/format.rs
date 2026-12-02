//! Formatação do visor: ALL, FIX, SCI, ENG, fração e DMS.
//! A vírgula é o separador decimal.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notation {
    All,
    Fix,
    Sci,
    Eng,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatSpec {
    pub notation: Notation,
    pub digits: u8,
    pub fraction: bool,
    pub dms: bool,
}

impl Default for FormatSpec {
    fn default() -> Self {
        Self {
            notation: Notation::All,
            digits: 6,
            fraction: false,
            dms: false,
        }
    }
}

impl FormatSpec {
    pub fn cycle_notation(&mut self) {
        self.notation = match self.notation {
            Notation::All => Notation::Fix,
            Notation::Fix => Notation::Sci,
            Notation::Sci => Notation::Eng,
            Notation::Eng => Notation::All,
        };
    }

    pub fn status_label(self) -> String {
        match self.notation {
            Notation::All => "ALL".into(),
            Notation::Fix => format!("FIX {}", self.digits),
            Notation::Sci => format!("SCI {}", self.digits),
            Notation::Eng => format!("ENG {}", self.digits),
        }
    }
}

pub fn format_value(x: f64, spec: FormatSpec) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    if spec.dms {
        return format_dms(x);
    }
    if spec.fraction {
        return format_fraction(x);
    }
    match spec.notation {
        Notation::All => format_all(x),
        Notation::Fix => format_fix(x, spec.digits),
        Notation::Sci => format_sci(x, spec.digits, false),
        Notation::Eng => format_sci(x, spec.digits, true),
    }
}

pub fn format_all(x: f64) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    if x == 0.0 {
        return "0,".into();
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    if ax >= 1e10 || ax < 1e-6 {
        return format_all_sci(x);
    }
    let sci = format!("{ax:.11e}");
    let Some((mant, exp_s)) = sci.split_once('e') else {
        return format_all_sci(x);
    };
    let Ok(exp) = exp_s.parse::<i32>() else {
        return format_all_sci(x);
    };
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    if !(-6..10).contains(&exp) {
        return format_all_sci(x);
    }
    let body = place_comma(&digits, exp + 1);
    with_sign(neg, body)
}

fn format_all_sci(x: f64) -> String {
    let sci = format_sci(x, 9, false);
    match sci.split_once('e') {
        Some((mant, exp)) => format!("{}e{exp}", mant.trim_end_matches('0')),
        None => sci,
    }
}

pub fn format_fix(x: f64, digits: u8) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    if x.abs() >= 1e15 {
        return format_sci(x, digits, false);
    }
    let digits = digits.min(9) as usize;
    let body = format!("{:.prec$}", x.abs(), prec = digits).replacen('.', ",", 1);
    with_sign(x.is_sign_negative(), body)
}

pub fn format_sci(x: f64, digits: u8, eng: bool) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    let digits = digits.min(9);
    if x == 0.0 {
        return format!("{}e+00", mantissa_zeros(digits));
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let raw = format!("{ax:.prec$e}", prec = digits as usize);
    let Some((mant_s, exp_s)) = raw.split_once('e') else {
        return "Erro".into();
    };
    let Ok(mut exp) = exp_s.parse::<i32>() else {
        return "Erro".into();
    };
    let Ok(mut mant) = mant_s.parse::<f64>() else {
        return "Erro".into();
    };
    if eng {
        let rem = exp.rem_euclid(3);
        if rem != 0 {
            exp -= rem;
            mant *= 10f64.powi(rem);
        }
    }
    let limit = if eng { 1000.0 } else { 10.0 };
    if mant >= limit {
        let bump = if eng { 3 } else { 1 };
        exp += bump;
        mant /= 10f64.powi(bump);
    }
    let mant_body = format!("{mant:.prec$}", prec = digits as usize).replacen('.', ",", 1);
    with_sign(neg, format!("{mant_body}e{exp:+03}"))
}

fn mantissa_zeros(digits: u8) -> String {
    if digits == 0 {
        "0".into()
    } else {
        format!("0,{:0>width$}", "", width = digits as usize)
    }
}

fn with_sign(neg: bool, body: String) -> String {
    let zero = body.chars().all(|c| matches!(c, '0' | ','));
    if neg && !zero {
        format!("-{body}")
    } else {
        body
    }
}

/// `digits` são os algarismos significativos, sem vírgula.
/// `pos` é quantos deles ficam antes da vírgula.
fn place_comma(digits: &str, pos: i32) -> String {
    let digits = if digits.is_empty() { "0" } else { digits };
    if pos <= 0 {
        let frac = digits.trim_end_matches('0');
        if frac.is_empty() {
            return "0,".into();
        }
        let zeros = (-pos) as usize;
        return format!("0,{zeros}{frac}", zeros = "0".repeat(zeros));
    }
    let pos = pos as usize;
    if pos >= digits.len() {
        let extra = pos - digits.len();
        return format!("{}{},", digits, "0".repeat(extra));
    }
    let (int, frac) = digits.split_at(pos);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        format!("{int},")
    } else {
        format!("{int},{frac}")
    }
}

pub fn format_fraction(x: f64) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let Some((num, den)) = approximate_fraction(ax, 10_000, 1e-9) else {
        return format_all(x);
    };
    if (ax - num as f64 / den as f64).abs() > 1e-8 {
        return format_all(x);
    }
    let whole = num / den;
    let rem = num % den;
    let body = if rem == 0 {
        format!("{whole}")
    } else if whole == 0 {
        format!("{rem}/{den}")
    } else {
        format!("{whole} {rem}/{den}")
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

fn approximate_fraction(x: f64, max_den: u64, tol: f64) -> Option<(i64, i64)> {
    if !x.is_finite() || x < 0.0 {
        return None;
    }
    let mut a = x;
    let mut h_prev: i64 = 0;
    let mut h: i64 = 1;
    let mut k_prev: i64 = 1;
    let mut k: i64 = 0;
    for _ in 0..40 {
        if !a.is_finite() {
            break;
        }
        let ai_f = a.floor();
        if ai_f > i64::MAX as f64 {
            break;
        }
        let ai = ai_f as i64;
        let h_next = ai.checked_mul(h)?.checked_add(h_prev)?;
        let k_next = ai.checked_mul(k)?.checked_add(k_prev)?;
        if k_next <= 0 || k_next as u64 > max_den {
            break;
        }
        h_prev = h;
        h = h_next;
        k_prev = k;
        k = k_next;
        if k != 0 && (x - h as f64 / k as f64).abs() < tol {
            break;
        }
        let frac = a - ai_f;
        if frac < 1e-12 {
            break;
        }
        a = 1.0 / frac;
    }
    if k == 0 {
        None
    } else {
        Some((h, k))
    }
}

pub fn format_dms(x: f64) -> String {
    if !x.is_finite() {
        return "Erro".into();
    }
    if x.abs() >= 1e9 {
        return format_all(x);
    }
    let neg = x.is_sign_negative();
    let total = (x.abs() * 360_000.0).round();
    if !total.is_finite() {
        return "Erro".into();
    }
    let mut hundredths = total as i64;
    if hundredths < 0 {
        hundredths = 0;
    }
    let mut seconds = hundredths / 100;
    let frac = (hundredths % 100) as u8;
    let mut minutes = seconds / 60;
    seconds %= 60;
    let degrees = minutes / 60;
    minutes %= 60;
    let body = format!("{degrees}°{minutes:02}'{seconds:02},{frac:02}\"");
    if neg && hundredths != 0 {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_hides_binary_noise() {
        let sum = 0.1 + 0.2;
        assert_eq!(format_all(sum), "0,3");
        assert_eq!(format_all(0.0), "0,");
        assert_eq!(format_all(-0.0), "0,");
        assert_eq!(format_all(5.0), "5,");
        assert_eq!(format_all(-5.0), "-5,");
        assert_eq!(format_all(12.5), "12,5");
        assert_eq!(format_all(0.03), "0,03");
        assert_eq!(format_all(150.0), "150,");
        assert_eq!(format_all(1e300), "1,e+300");
        assert_eq!(format_all(-1.5e20), "-1,5e+20");
        assert_eq!(format_all(1.0 / 3.0 * 1e-9), "3,333333333e-10");
    }

    #[test]
    fn fix_sci_eng() {
        assert_eq!(format_fix(1.0 / 3.0, 6), "0,333333");
        assert_eq!(format_fix(-1.2, 2), "-1,20");
        assert_eq!(format_fix(-0.001, 2), "0,00");
        let sci = format_sci(12345.0, 4, false);
        assert_eq!(sci, "1,2345e+04");
        let eng = format_sci(12345.0, 4, true);
        assert_eq!(eng, "12,3450e+03");
        assert_eq!(format_sci(0.0, 2, false), "0,00e+00");
    }

    #[test]
    fn fractions_and_dms() {
        assert_eq!(format_fraction(0.5), "1/2");
        assert_eq!(format_fraction(1.5), "1 1/2");
        assert_eq!(format_fraction(2.0), "2");
        assert_eq!(format_fraction(-1.25), "-1 1/4");
        assert_eq!(format_fraction(1.0 / 3.0), "1/3");
        assert_eq!(format_dms(12.5), "12°30'00,00\"");
        assert_eq!(format_dms(-1.0), "-1°00'00,00\"");
    }
}
