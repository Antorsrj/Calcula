//! Funções puras: trigonometria, combinatória e edição do buffer de entrada.

use std::f64::consts::PI;

use super::{
    AngleMode, CalcError, Entry, MAX_ENTRY, MAX_EXP_DIGITS, MAX_MANTISSA_DIGITS, MAX_STACK,
};

#[derive(Clone, Copy)]
pub(super) enum Trig {
    Sin,
    Cos,
    Tan,
}

pub(super) fn eval_trig(
    kind: Trig,
    x: f64,
    angle: AngleMode,
    hyperbolic: bool,
    inverse: bool,
) -> Result<f64, CalcError> {
    if hyperbolic {
        return match (kind, inverse) {
            (Trig::Sin, false) => finite(x.sinh()),
            (Trig::Cos, false) => finite(x.cosh()),
            (Trig::Tan, false) => finite(x.tanh()),
            (Trig::Sin, true) => finite(x.asinh()),
            (Trig::Cos, true) => {
                if x < 1.0 {
                    Err(CalcError::Domain)
                } else {
                    finite(x.acosh())
                }
            }
            (Trig::Tan, true) => {
                if x.abs() >= 1.0 {
                    Err(CalcError::Domain)
                } else {
                    finite(x.atanh())
                }
            }
        };
    }
    if inverse {
        let rad = match kind {
            Trig::Sin => {
                if x.abs() > 1.0 {
                    return Err(CalcError::Domain);
                }
                x.asin()
            }
            Trig::Cos => {
                if x.abs() > 1.0 {
                    return Err(CalcError::Domain);
                }
                x.acos()
            }
            Trig::Tan => x.atan(),
        };
        return finite(from_radians(rad, angle));
    }
    let (s, c) = sin_cos(x, angle);
    match kind {
        Trig::Sin => finite(s),
        Trig::Cos => finite(c),
        Trig::Tan => {
            if c.abs() < 1e-15 {
                Err(CalcError::Domain)
            } else {
                finite(s / c)
            }
        }
    }
}

pub(super) fn sin_cos(x: f64, angle: AngleMode) -> (f64, f64) {
    let deg = match angle {
        AngleMode::Deg => x.rem_euclid(360.0),
        AngleMode::Rad => x.to_degrees().rem_euclid(360.0),
        AngleMode::Grad => (x * 0.9).rem_euclid(360.0),
    };
    const KNOWN: [f64; 17] = [
        0.0, 30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 180.0, 210.0, 225.0, 240.0, 270.0, 300.0,
        315.0, 330.0, 360.0,
    ];
    for k in KNOWN {
        if (deg - k).abs() < 1e-9 {
            let r = k.to_radians();
            return (r.sin(), r.cos());
        }
    }
    let rad = to_radians(x, angle);
    let (s, c) = rad.sin_cos();
    let s = if s.abs() < 1e-15 { 0.0 } else { s };
    let c = if c.abs() < 1e-15 { 0.0 } else { c };
    (s, c)
}

pub(super) fn to_radians(x: f64, angle: AngleMode) -> f64 {
    match angle {
        AngleMode::Deg => x.to_radians(),
        AngleMode::Rad => x,
        AngleMode::Grad => x * PI / 200.0,
    }
}

pub(super) fn from_radians(rad: f64, angle: AngleMode) -> f64 {
    match angle {
        AngleMode::Deg => rad.to_degrees(),
        AngleMode::Rad => rad,
        AngleMode::Grad => rad * 200.0 / PI,
    }
}

pub(super) fn finite(v: f64) -> Result<f64, CalcError> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(non_finite(v))
    }
}

pub(super) fn non_finite(v: f64) -> CalcError {
    if v.is_nan() {
        CalcError::Domain
    } else {
        CalcError::Overflow
    }
}

pub(super) fn pow(y: f64, x: f64) -> Result<f64, CalcError> {
    finite(y.powf(x))
}

pub(super) fn yroot(y: f64, x: f64) -> Result<f64, CalcError> {
    if x == 0.0 {
        return Err(CalcError::DivZero);
    }
    if y < 0.0 {
        let r = x.round();
        if (x - r).abs() > 1e-9 {
            return Err(CalcError::Domain);
        }
        let n = r as i64;
        if n % 2 == 0 {
            return Err(CalcError::Domain);
        }
        return finite(-(-y).powf(1.0 / x));
    }
    finite(y.powf(1.0 / x))
}

pub(super) fn delta_percent(y: f64, x: f64) -> Result<f64, CalcError> {
    if y == 0.0 {
        Err(CalcError::DivZero)
    } else {
        finite((x - y) / y * 100.0)
    }
}

pub(super) fn factorial(x: f64) -> Result<f64, CalcError> {
    let n = as_u64(x)?;
    if n > 170 {
        return Err(CalcError::Overflow);
    }
    let mut acc = 1.0;
    for i in 2..=n {
        acc *= i as f64;
    }
    finite(acc)
}

pub(super) fn ncr(n: f64, r: f64) -> Result<f64, CalcError> {
    let n = as_u64(n)?;
    let r = as_u64(r)?;
    if r > n {
        return Err(CalcError::Domain);
    }
    let r = r.min(n - r);
    let mut acc = 1.0;
    for i in 0..r {
        acc *= (n - i) as f64;
        acc /= (i + 1) as f64;
    }
    finite(acc)
}

pub(super) fn npr(n: f64, r: f64) -> Result<f64, CalcError> {
    let n = as_u64(n)?;
    let r = as_u64(r)?;
    if r > n {
        return Err(CalcError::Domain);
    }
    let mut acc = 1.0;
    for i in 0..r {
        acc *= (n - i) as f64;
    }
    finite(acc)
}

pub(super) fn as_u64(x: f64) -> Result<u64, CalcError> {
    if !(0.0..((1u64 << 53) as f64)).contains(&x) {
        return Err(CalcError::Domain);
    }
    let r = x.round();
    if (x - r).abs() > 1e-9 {
        return Err(CalcError::Domain);
    }
    Ok(r as u64)
}

pub(super) fn modulo(y: f64, x: f64) -> Result<f64, CalcError> {
    if x == 0.0 {
        return Err(CalcError::DivZero);
    }
    finite(y - x * (y / x).floor())
}

pub(super) fn commit_into(stack: &mut Vec<f64>, entry: &Entry) -> Result<(), CalcError> {
    if let Entry::Buffer(s) = entry {
        let v = parse_entry(s)?;
        if stack.len() >= MAX_STACK {
            return Err(CalcError::StackFull);
        }
        stack.push(v);
    }
    Ok(())
}

pub(super) fn parse_entry(s: &str) -> Result<f64, CalcError> {
    let mut t = s.replace(',', ".");
    if let Some(e) = t.find(['e', 'E']) {
        let exp = &t[e + 1..];
        if exp.is_empty() || exp == "-" || exp == "+" || exp == "." || exp == "-." || exp == "+." {
            t.truncate(e);
        }
    }
    if t.ends_with('.') {
        t.pop();
    }
    if t.is_empty() || t == "-" || t == "+" {
        return Ok(0.0);
    }
    let v: f64 = t.parse().map_err(|_| CalcError::Invalid)?;
    finite(v)
}

pub(super) fn push_digit(buf: &mut String, d: char) {
    if buf.len() >= MAX_ENTRY {
        return;
    }
    if let Some(e) = buf.find('e') {
        let exp = &buf[e + 1..];
        let digits = exp.chars().filter(|c| c.is_ascii_digit()).count();
        if digits >= MAX_EXP_DIGITS {
            return;
        }
        if exp.is_empty() || exp == "-" || exp == "+" {
            buf.push(d);
            return;
        }
        if exp == "0" || exp == "-0" || exp == "+0" {
            let sign = if exp.starts_with('-') {
                "-"
            } else if exp.starts_with('+') {
                "+"
            } else {
                ""
            };
            buf.truncate(e + 1);
            buf.push_str(sign);
            buf.push(d);
            return;
        }
        buf.push(d);
        return;
    }
    let unsigned = buf.trim_start_matches('-');
    if unsigned.chars().filter(|c| c.is_ascii_digit()).count() >= MAX_MANTISSA_DIGITS {
        return;
    }
    if unsigned == "0" {
        let neg = buf.starts_with('-');
        buf.clear();
        if neg {
            buf.push('-');
        }
        buf.push(d);
        return;
    }
    buf.push(d);
}

pub(super) fn push_decimal(buf: &mut String) {
    if buf.len() >= MAX_ENTRY || buf.contains('e') || buf.contains(',') {
        return;
    }
    if buf.is_empty() || buf == "-" {
        buf.push_str("0,");
        return;
    }
    buf.push(',');
}

pub(super) fn push_exp(buf: &mut String) {
    if buf.len() >= MAX_ENTRY || buf.contains('e') {
        return;
    }
    if buf.is_empty() {
        buf.push_str("1,e");
        return;
    }
    if buf == "-" {
        buf.push_str("1,e");
        return;
    }
    buf.push('e');
}

pub(super) fn toggle_sign(buf: &mut String) {
    if let Some(e) = buf.find('e') {
        let head = buf[..=e].to_string();
        let exp = buf[e + 1..].to_string();
        buf.clear();
        buf.push_str(&head);
        if let Some(rest) = exp.strip_prefix('-') {
            buf.push_str(rest);
        } else if let Some(rest) = exp.strip_prefix('+') {
            buf.push('-');
            buf.push_str(rest);
        } else {
            buf.push('-');
            buf.push_str(&exp);
        }
        return;
    }
    if buf.starts_with('-') {
        buf.remove(0);
    } else {
        buf.insert(0, '-');
    }
}
