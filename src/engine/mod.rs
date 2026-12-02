//! Motor RPN: pilha ilimitada, buffer de edição, memória e desfazer.
//! Não depende de GTK.

mod constants;
mod format;
mod math;
mod units;

use std::f64::consts::{E, PI};

use math::{
    commit_into, delta_percent, eval_trig, factorial, finite, modulo, ncr, npr, parse_entry, pow,
    push_decimal, push_digit, push_exp, toggle_sign, yroot, Trig,
};

pub use constants::LIST as CONSTANTS;
pub use format::{FormatSpec, Notation};
pub use units::{unit_labels, Category};

const MAX_STACK: usize = 10_000;
const MAX_UNDO: usize = 100;
const MAX_ENTRY: usize = 64;
const MAX_MANTISSA_DIGITS: usize = 16;
const MAX_EXP_DIGITS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMode {
    Deg,
    Rad,
    Grad,
}

impl AngleMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Deg => "DEG",
            Self::Rad => "RAD",
            Self::Grad => "GRAD",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Deg => Self::Rad,
            Self::Rad => Self::Grad,
            Self::Grad => Self::Deg,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Empty,
    Buffer(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CalcError {
    Domain,
    DivZero,
    Invalid,
    Overflow,
    StackFull,
}

impl CalcError {
    fn message(self) -> &'static str {
        match self {
            Self::Domain => "Fora do domínio",
            Self::DivZero => "Divisão por zero",
            Self::Invalid => "Número inválido",
            Self::Overflow => "Estouro",
            Self::StackFull => "Pilha cheia",
        }
    }
}

#[derive(Clone, Debug)]
struct Snapshot {
    stack: Vec<f64>,
    entry: Entry,
    angle: AngleMode,
    spec: FormatSpec,
    memory: f64,
    regs: [f64; 10],
    last_x: Option<f64>,
    ans: Option<f64>,
}

/// Uma função da calculadora. Cada botão e cada atalho dispara uma.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Decimal,
    Exp,
    Chs,
    Enter,
    Backspace,
    ClearEntry,
    Cls,
    Undo,
    Add,
    Sub,
    Mul,
    Div,
    Percent,
    DeltaPercent,
    Mod,
    Sqrt,
    Square,
    Cube,
    Cbrt,
    Pow,
    YRoot,
    Recip,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Ln,
    Log,
    ExpE,
    TenPow,
    Factorial,
    Ncr,
    Npr,
    Pi,
    EulerE,
    Drop,
    Swap,
    LastX,
    Ans,
    Fraction,
    Dms,
    CycleAngle,
    ConvertAngle,
    CycleFormat,
    Ms,
    Mr,
    Mplus,
    Mminus,
}

#[derive(Clone, Debug)]
pub struct View {
    /// Valores formatados do topo (X) para baixo, no máximo o limite pedido.
    pub levels: Vec<String>,
    pub stack_size: usize,
    pub entry: Option<String>,
    pub error: Option<&'static str>,
    pub angle: AngleMode,
    pub spec: FormatSpec,
    pub memory: f64,
}

pub struct Calculator {
    stack: Vec<f64>,
    entry: Entry,
    angle: AngleMode,
    spec: FormatSpec,
    memory: f64,
    regs: [f64; 10],
    last_x: Option<f64>,
    ans: Option<f64>,
    error: Option<CalcError>,
    undo: Vec<Snapshot>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

impl Calculator {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            entry: Entry::Empty,
            angle: AngleMode::Deg,
            spec: FormatSpec::default(),
            memory: 0.0,
            regs: [0.0; 10],
            last_x: None,
            ans: None,
            error: None,
            undo: Vec::new(),
        }
    }

    pub fn apply(&mut self, key: Key) {
        // Qualquer tecla apaga a mensagem de erro; ⌫ e Esc só fazem isso.
        if self.error.take().is_some() && matches!(key, Key::Backspace | Key::ClearEntry) {
            return;
        }
        match key {
            Key::Digit(d) => self.edit_entry(|buf| push_digit(buf, char::from(b'0' + d))),
            Key::Decimal => self.edit_entry(push_decimal),
            Key::Exp => self.edit_entry(push_exp),
            Key::Chs => self.chs(),
            Key::Enter => self.enter(),
            Key::Backspace => self.backspace(),
            Key::ClearEntry => self.clear_entry(),
            Key::Cls => self.change(|c| {
                c.stack.clear();
                c.entry = Entry::Empty;
            }),
            Key::Undo => self.undo(),
            Key::Add => self.binary(|y, x| finite(y + x)),
            Key::Sub => self.binary(|y, x| finite(y - x)),
            Key::Mul => self.binary(|y, x| finite(y * x)),
            Key::Div => self.binary(|y, x| {
                if x == 0.0 {
                    Err(CalcError::DivZero)
                } else {
                    finite(y / x)
                }
            }),
            Key::Percent => self.binary(|y, x| finite(y * x / 100.0)),
            Key::DeltaPercent => self.binary(delta_percent),
            Key::Mod => self.binary(modulo),
            Key::Sqrt => self.unary(|x| {
                if x < 0.0 {
                    Err(CalcError::Domain)
                } else {
                    finite(x.sqrt())
                }
            }),
            Key::Square => self.unary(|x| finite(x * x)),
            Key::Cube => self.unary(|x| finite(x * x * x)),
            Key::Cbrt => self.unary(|x| finite(x.cbrt())),
            Key::Pow => self.binary(pow),
            Key::YRoot => self.binary(yroot),
            Key::Recip => self.unary(|x| {
                if x == 0.0 {
                    Err(CalcError::DivZero)
                } else {
                    finite(1.0 / x)
                }
            }),
            Key::Sin => self.trig(Trig::Sin, false, false),
            Key::Cos => self.trig(Trig::Cos, false, false),
            Key::Tan => self.trig(Trig::Tan, false, false),
            Key::Asin => self.trig(Trig::Sin, false, true),
            Key::Acos => self.trig(Trig::Cos, false, true),
            Key::Atan => self.trig(Trig::Tan, false, true),
            Key::Sinh => self.trig(Trig::Sin, true, false),
            Key::Cosh => self.trig(Trig::Cos, true, false),
            Key::Tanh => self.trig(Trig::Tan, true, false),
            Key::Asinh => self.trig(Trig::Sin, true, true),
            Key::Acosh => self.trig(Trig::Cos, true, true),
            Key::Atanh => self.trig(Trig::Tan, true, true),
            Key::Ln => self.unary(|x| {
                if x <= 0.0 {
                    Err(CalcError::Domain)
                } else {
                    finite(x.ln())
                }
            }),
            Key::Log => self.unary(|x| {
                if x <= 0.0 {
                    Err(CalcError::Domain)
                } else {
                    finite(x.log10())
                }
            }),
            Key::ExpE => self.unary(|x| finite(x.exp())),
            Key::TenPow => self.unary(|x| finite(10f64.powf(x))),
            Key::Factorial => self.unary(factorial),
            Key::Ncr => self.binary(ncr),
            Key::Npr => self.binary(npr),
            Key::Pi => self.push_number(PI),
            Key::EulerE => self.push_number(E),
            Key::Drop => self.drop_x(),
            Key::Swap => self.edit_stack(|s| {
                let x = s.pop().unwrap_or(0.0);
                let y = s.pop().unwrap_or(0.0);
                s.push(x);
                s.push(y);
                Ok(())
            }),
            Key::LastX => {
                if let Some(v) = self.last_x {
                    self.push_number(v);
                }
            }
            Key::Ans => {
                if let Some(v) = self.ans {
                    self.push_number(v);
                }
            }
            Key::Fraction => self.change(|c| c.spec.fraction = !c.spec.fraction),
            Key::Dms => self.change(|c| c.spec.dms = !c.spec.dms),
            Key::CycleAngle => self.change(|c| c.angle = c.angle.next()),
            Key::ConvertAngle => {
                let angle = self.angle;
                self.unary(move |x| {
                    finite(match angle {
                        AngleMode::Deg => x.to_radians(),
                        AngleMode::Rad => x * 200.0 / PI,
                        AngleMode::Grad => x * 0.9,
                    })
                });
            }
            Key::CycleFormat => self.change(|c| c.spec.cycle_notation()),
            Key::Ms => self.with_x(|c, x| c.memory = x),
            Key::Mr => self.push_number(self.memory),
            Key::Mplus => self.with_x(|c, x| c.memory = normalize(c.memory + x)),
            Key::Mminus => self.with_x(|c, x| c.memory = normalize(c.memory - x)),
        }
    }

    pub fn set_notation(&mut self, notation: Notation) {
        self.error = None;
        self.change(|c| c.spec.notation = notation);
    }

    pub fn set_digits(&mut self, n: u8) {
        self.error = None;
        self.change(|c| c.spec.digits = n.min(9));
    }

    pub fn sto(&mut self, index: usize) {
        self.error = None;
        if index < 10 {
            self.with_x(|c, x| c.regs[index] = x);
        }
    }

    pub fn rcl(&mut self, index: usize) {
        self.error = None;
        if let Some(&value) = self.regs.get(index) {
            self.push_number(value);
        }
    }

    pub fn register(&self, index: usize) -> f64 {
        self.regs.get(index).copied().unwrap_or(0.0)
    }

    pub fn convert_units(&mut self, cat: Category, from: usize, to: usize) {
        self.error = None;
        self.unary(move |x| units::convert(cat, from, to, x).ok_or(CalcError::Domain));
    }

    /// X na unidade de origem e o resultado na de destino, prontos para o visor.
    pub fn convert_preview(
        &self,
        cat: Category,
        from: usize,
        to: usize,
    ) -> Option<(String, String)> {
        let x = self.x_number();
        let result = units::convert(cat, from, to, x)?;
        Some((plain(&self.fmt(x)), plain(&self.fmt(result))))
    }

    pub fn push_constant(&mut self, index: usize) {
        self.error = None;
        if let Some(c) = CONSTANTS.get(index) {
            self.push_number(c.value);
        }
    }

    // Níveis da pilha contam a partir do topo: 0 é X, 1 é Y.
    // Um buffer aberto é confirmado antes e passa a ser o novo X,
    // mas o nível escolhido continua apontando para o mesmo valor.

    /// Empurra uma cópia do nível para X.
    pub fn pick(&mut self, level: usize) {
        let Some(at) = self.level_index(level) else {
            return;
        };
        self.edit_stack(|s| {
            let v = s[at];
            s.push(v);
            check_size(s)
        });
    }

    /// Tira o nível do lugar e o coloca em X.
    pub fn roll_to_x(&mut self, level: usize) {
        let Some(at) = self.level_index(level) else {
            return;
        };
        self.edit_stack(|s| {
            let v = s.remove(at);
            s.push(v);
            Ok(())
        });
    }

    pub fn swap_with_x(&mut self, level: usize) {
        let Some(at) = self.level_index(level) else {
            return;
        };
        self.edit_stack(|s| {
            let top = s.len() - 1;
            s.swap(at, top);
            Ok(())
        });
    }

    pub fn remove_level(&mut self, level: usize) {
        let Some(at) = self.level_index(level) else {
            return;
        };
        self.edit_stack(|s| {
            s.remove(at);
            Ok(())
        });
    }

    pub fn level_text(&self, level: usize) -> Option<String> {
        let at = self.level_index(level)?;
        Some(plain(&self.fmt(self.stack[at])))
    }

    pub fn paste(&mut self, text: &str) -> bool {
        let cleaned: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.is_empty() || cleaned.len() > MAX_ENTRY {
            return false;
        }
        let normalized = cleaned.replace('.', ",");
        if parse_entry(&normalized).is_err() {
            return false;
        }
        self.error = None;
        let snap = self.snapshot();
        self.entry = Entry::Buffer(normalized);
        self.push_undo(snap);
        true
    }

    /// O texto de X como aparece no visor, sem a vírgula final dos inteiros.
    pub fn copy_text(&self) -> Option<String> {
        if self.error.is_some() {
            return None;
        }
        Some(match &self.entry {
            Entry::Buffer(s) => plain(s),
            Entry::Empty => plain(&self.fmt(self.x_number())),
        })
    }

    pub fn x_number(&self) -> f64 {
        match &self.entry {
            Entry::Buffer(s) => parse_entry(s).unwrap_or(0.0),
            Entry::Empty => self.stack.last().copied().unwrap_or(0.0),
        }
    }

    pub fn view(&self, limit: usize) -> View {
        View {
            levels: self
                .stack
                .iter()
                .rev()
                .take(limit)
                .map(|v| self.fmt(*v))
                .collect(),
            stack_size: self.stack.len(),
            entry: match &self.entry {
                Entry::Buffer(s) => Some(s.clone()),
                Entry::Empty => None,
            },
            error: self.error.map(CalcError::message),
            angle: self.angle,
            spec: self.spec,
            memory: self.memory,
        }
    }

    fn level_index(&self, level: usize) -> Option<usize> {
        (level < self.stack.len()).then(|| self.stack.len() - 1 - level)
    }

    fn edit_entry(&mut self, f: impl FnOnce(&mut String)) {
        match &mut self.entry {
            Entry::Buffer(s) => f(s),
            Entry::Empty => {
                let mut s = String::new();
                f(&mut s);
                if !s.is_empty() {
                    self.entry = Entry::Buffer(s);
                }
            }
        }
    }

    fn chs(&mut self) {
        if let Entry::Buffer(s) = &mut self.entry {
            toggle_sign(s);
        } else {
            self.unary(|x| Ok(if x == 0.0 { 0.0 } else { -x }));
        }
    }

    fn enter(&mut self) {
        if matches!(self.entry, Entry::Buffer(_)) {
            self.edit_stack(|_| Ok(()));
        } else {
            self.edit_stack(|s| {
                if s.is_empty() {
                    s.push(0.0);
                }
                let v = s[s.len() - 1];
                s.push(v);
                check_size(s)
            });
        }
    }

    fn drop_x(&mut self) {
        if matches!(self.entry, Entry::Buffer(_)) {
            self.change(|c| c.entry = Entry::Empty);
        } else if !self.stack.is_empty() {
            self.change(|c| {
                c.stack.pop();
            });
        }
    }

    fn backspace(&mut self) {
        if let Entry::Buffer(s) = &mut self.entry {
            s.pop();
            if s.is_empty() || s == "-" {
                self.entry = Entry::Empty;
            }
        } else if !self.stack.is_empty() {
            self.change(|c| {
                if let Some(top) = c.stack.last_mut() {
                    *top = 0.0;
                }
            });
        }
    }

    fn clear_entry(&mut self) {
        if matches!(self.entry, Entry::Buffer(_)) {
            self.change(|c| c.entry = Entry::Empty);
        }
    }

    fn undo(&mut self) {
        if let Some(snap) = self.undo.pop() {
            self.stack = snap.stack;
            self.entry = snap.entry;
            self.angle = snap.angle;
            self.spec = snap.spec;
            self.memory = snap.memory;
            self.regs = snap.regs;
            self.last_x = snap.last_x;
            self.ans = snap.ans;
        }
    }

    fn push_number(&mut self, value: f64) {
        if !value.is_finite() {
            self.error = Some(CalcError::Overflow);
            return;
        }
        self.edit_stack(|s| {
            s.push(value);
            check_size(s)
        });
    }

    fn unary(&mut self, f: impl FnOnce(f64) -> Result<f64, CalcError>) {
        let had_buffer = matches!(self.entry, Entry::Buffer(_));
        let x = match &self.entry {
            Entry::Buffer(s) => match parse_entry(s) {
                Ok(v) => v,
                Err(e) => {
                    self.error = Some(e);
                    return;
                }
            },
            Entry::Empty => self.stack.last().copied().unwrap_or(0.0),
        };
        let r = match f(x).and_then(finite) {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        if had_buffer && self.stack.len() >= MAX_STACK {
            self.error = Some(CalcError::StackFull);
            return;
        }
        let snap = self.snapshot();
        if had_buffer || self.stack.is_empty() {
            self.stack.push(r);
        } else if let Some(top) = self.stack.last_mut() {
            *top = r;
        }
        self.entry = Entry::Empty;
        self.last_x = Some(x);
        self.ans = Some(r);
        self.push_undo(snap);
    }

    fn binary(&mut self, f: impl FnOnce(f64, f64) -> Result<f64, CalcError>) {
        let mut stack = self.stack.clone();
        if let Err(e) = commit_into(&mut stack, &self.entry) {
            self.error = Some(e);
            return;
        }
        let x = stack.pop().unwrap_or(0.0);
        let y = stack.pop().unwrap_or(0.0);
        let r = match f(y, x).and_then(finite) {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        let snap = self.snapshot();
        stack.push(r);
        self.stack = stack;
        self.entry = Entry::Empty;
        self.last_x = Some(x);
        self.ans = Some(r);
        self.push_undo(snap);
    }

    fn trig(&mut self, kind: Trig, hyperbolic: bool, inverse: bool) {
        let angle = self.angle;
        self.unary(move |x| eval_trig(kind, x, angle, hyperbolic, inverse));
    }

    /// Confirma o buffer, aplica `f` numa cópia da pilha e só grava se der certo.
    fn edit_stack(&mut self, f: impl FnOnce(&mut Vec<f64>) -> Result<(), CalcError>) {
        let mut stack = self.stack.clone();
        if let Err(e) = commit_into(&mut stack, &self.entry).and_then(|()| f(&mut stack)) {
            self.error = Some(e);
            return;
        }
        let snap = self.snapshot();
        self.stack = stack;
        self.entry = Entry::Empty;
        self.push_undo(snap);
    }

    /// Confirma o buffer e entrega X para `f`, que grava em memória ou registrador.
    fn with_x(&mut self, f: impl FnOnce(&mut Self, f64)) {
        let mut stack = self.stack.clone();
        if let Err(e) = commit_into(&mut stack, &self.entry) {
            self.error = Some(e);
            return;
        }
        let x = stack.last().copied().unwrap_or(0.0);
        let snap = self.snapshot();
        self.stack = stack;
        self.entry = Entry::Empty;
        f(self, x);
        self.push_undo(snap);
    }

    fn change(&mut self, f: impl FnOnce(&mut Self)) {
        let snap = self.snapshot();
        f(self);
        self.push_undo(snap);
    }

    fn fmt(&self, x: f64) -> String {
        format::format_value(x, self.spec)
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            stack: self.stack.clone(),
            entry: self.entry.clone(),
            angle: self.angle,
            spec: self.spec,
            memory: self.memory,
            regs: self.regs,
            last_x: self.last_x,
            ans: self.ans,
        }
    }

    fn push_undo(&mut self, snap: Snapshot) {
        if self.undo.len() == MAX_UNDO {
            self.undo.remove(0);
        }
        self.undo.push(snap);
    }
}

fn check_size(stack: &[f64]) -> Result<(), CalcError> {
    if stack.len() > MAX_STACK {
        Err(CalcError::StackFull)
    } else {
        Ok(())
    }
}

fn normalize(v: f64) -> f64 {
    if v == 0.0 {
        0.0
    } else {
        v
    }
}

/// Tira a vírgula final que o visor põe nos inteiros.
fn plain(text: &str) -> String {
    text.strip_suffix(',').unwrap_or(text).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O que o usuário vê, do topo para baixo: buffer ou erro primeiro, depois a pilha.
    fn shown(c: &Calculator) -> Vec<String> {
        let v = c.view(usize::MAX);
        let mut items = v.levels;
        if let Some(e) = v.entry {
            items.insert(0, e);
        }
        if let Some(msg) = v.error {
            if items.is_empty() {
                items.push(msg.into());
            } else {
                items[0] = msg.into();
            }
        }
        if items.is_empty() {
            items.push("0,".into());
        }
        items
    }

    fn level(c: &Calculator, n: usize) -> String {
        shown(c).get(n).cloned().unwrap_or_default()
    }

    fn x(c: &Calculator) -> String {
        level(c, 0)
    }

    fn y(c: &Calculator) -> String {
        level(c, 1)
    }

    fn keys(c: &mut Calculator, s: &str) {
        for ch in s.chars() {
            c.apply(match ch {
                '0'..='9' => Key::Digit(ch as u8 - b'0'),
                ',' | '.' => Key::Decimal,
                'e' | 'E' => Key::Exp,
                _ => panic!("tecla inesperada {ch}"),
            });
        }
    }

    #[test]
    fn fresh_calculator_is_empty() {
        let c = Calculator::new();
        let v = c.view(10);
        assert!(v.levels.is_empty());
        assert_eq!(v.entry, None);
        assert_eq!(v.stack_size, 0);
        assert_eq!(v.angle, AngleMode::Deg);
        assert_eq!(x(&c), "0,");
    }

    #[test]
    fn basic_rpn_addition() {
        let mut c = Calculator::new();
        keys(&mut c, "2");
        c.apply(Key::Enter);
        keys(&mut c, "3");
        let v = c.view(10);
        assert_eq!(v.entry.as_deref(), Some("3"));
        assert_eq!(v.levels, ["2,"]);
        c.apply(Key::Add);
        assert_eq!(c.view(10).levels, ["5,"]);
        assert_eq!(c.view(10).entry, None);
    }

    #[test]
    fn decimal_addition_hides_binary_noise() {
        let mut c = Calculator::new();
        keys(&mut c, "0,1");
        c.apply(Key::Enter);
        keys(&mut c, "0,2");
        c.apply(Key::Add);
        assert_eq!(x(&c), "0,3");
    }

    #[test]
    fn enter_on_empty_duplicates_zero() {
        let mut c = Calculator::new();
        c.apply(Key::Enter);
        assert_eq!(c.view(10).levels, ["0,", "0,"]);
    }

    #[test]
    fn view_limit_keeps_top_levels() {
        let mut c = Calculator::new();
        for d in 1..=6 {
            c.apply(Key::Digit(d));
            c.apply(Key::Enter);
        }
        let v = c.view(4);
        assert_eq!(v.stack_size, 6);
        assert_eq!(v.levels, ["6,", "5,", "4,", "3,"]);
    }

    #[test]
    fn division_by_zero_keeps_stack() {
        let mut c = Calculator::new();
        keys(&mut c, "8");
        c.apply(Key::Enter);
        keys(&mut c, "0");
        c.apply(Key::Div);
        assert_eq!(c.view(10).error, Some("Divisão por zero"));
        c.apply(Key::Backspace);
        let v = c.view(10);
        assert_eq!(v.error, None);
        assert_eq!(v.levels, ["8,"]);
        assert_eq!(v.entry.as_deref(), Some("0"));
    }

    #[test]
    fn any_key_after_error_clears_it_and_runs() {
        let mut c = Calculator::new();
        keys(&mut c, "1");
        c.apply(Key::Chs);
        c.apply(Key::Sqrt);
        assert_eq!(x(&c), "Fora do domínio");
        c.apply(Key::Chs);
        assert_eq!(x(&c), "1");
        c.apply(Key::Sqrt);
        assert_eq!(x(&c), "1,");
    }

    #[test]
    fn cls_and_undo() {
        let mut c = Calculator::new();
        keys(&mut c, "4");
        c.apply(Key::Enter);
        keys(&mut c, "5");
        c.apply(Key::Enter);
        c.apply(Key::Cls);
        assert_eq!(c.view(10).stack_size, 0);
        c.apply(Key::Undo);
        assert_eq!(c.view(10).levels, ["5,", "4,"]);
    }

    #[test]
    fn trig_in_degrees_and_inverses() {
        let mut c = Calculator::new();
        keys(&mut c, "90");
        c.apply(Key::Sin);
        assert_eq!(x(&c), "1,");
        c.apply(Key::Asin);
        assert_eq!(x(&c), "90,");
        keys(&mut c, "45");
        c.apply(Key::Tan);
        assert_eq!(x(&c), "1,");
        c.apply(Key::Atan);
        assert_eq!(x(&c), "45,");
    }

    #[test]
    fn radians_and_hyperbolic() {
        let mut c = Calculator::new();
        c.apply(Key::CycleAngle);
        assert_eq!(c.view(1).angle, AngleMode::Rad);
        c.apply(Key::Pi);
        keys(&mut c, "2");
        c.apply(Key::Div);
        c.apply(Key::Sin);
        assert_eq!(x(&c), "1,");

        let mut c = Calculator::new();
        c.apply(Key::Sinh);
        assert_eq!(x(&c), "0,");
        keys(&mut c, "1");
        c.apply(Key::Cosh);
        c.apply(Key::Acosh);
        assert_eq!(x(&c), "1,");
        keys(&mut c, "2");
        c.apply(Key::Atanh);
        assert_eq!(x(&c), "Fora do domínio");
    }

    #[test]
    fn angle_conversion_does_not_change_mode() {
        let mut c = Calculator::new();
        keys(&mut c, "180");
        c.apply(Key::ConvertAngle);
        assert!((c.x_number() - PI).abs() < 1e-12);
        assert_eq!(c.view(1).angle, AngleMode::Deg);
    }

    #[test]
    fn powers_roots_percent_mod_and_combinatorics() {
        let check = |input: &[(&str, Option<Key>)], want: &str| {
            let mut c = Calculator::new();
            for (digits, key) in input {
                keys(&mut c, digits);
                if let Some(k) = key {
                    c.apply(*k);
                }
            }
            assert_eq!(x(&c), want);
        };
        check(&[("2", Some(Key::Enter)), ("10", Some(Key::Pow))], "1024,");
        check(&[("27", Some(Key::Enter)), ("3", Some(Key::YRoot))], "3,");
        check(
            &[("200", Some(Key::Enter)), ("10", Some(Key::Percent))],
            "20,",
        );
        check(
            &[("50", Some(Key::Enter)), ("75", Some(Key::DeltaPercent))],
            "50,",
        );
        check(&[("17", Some(Key::Enter)), ("5", Some(Key::Mod))], "2,");
        check(&[("5", Some(Key::Factorial))], "120,");
        check(&[("10", Some(Key::Enter)), ("3", Some(Key::Ncr))], "120,");
        check(&[("10", Some(Key::Enter)), ("3", Some(Key::Npr))], "720,");
        check(&[("3", Some(Key::Cube))], "27,");
        check(&[("64", Some(Key::Cbrt))], "4,");
        check(&[("4", Some(Key::Recip))], "0,25");
        check(&[("2", Some(Key::TenPow))], "100,");
    }

    #[test]
    fn memory_lastx_and_ans() {
        let mut c = Calculator::new();
        keys(&mut c, "2");
        c.apply(Key::Enter);
        keys(&mut c, "3");
        c.apply(Key::Add);
        c.apply(Key::Ms);
        assert_eq!(c.view(1).memory, 5.0);
        c.apply(Key::Drop);
        c.apply(Key::Mr);
        assert_eq!(x(&c), "5,");
        c.apply(Key::LastX);
        assert_eq!(x(&c), "3,");
        c.apply(Key::Ans);
        assert_eq!(x(&c), "5,");
        keys(&mut c, "1");
        c.apply(Key::Mplus);
        assert_eq!(c.view(1).memory, 6.0);
        c.apply(Key::Mminus);
        c.apply(Key::Mminus);
        assert_eq!(c.view(1).memory, 4.0);
    }

    #[test]
    fn registers() {
        let mut c = Calculator::new();
        keys(&mut c, "7");
        c.sto(2);
        assert_eq!(c.register(2), 7.0);
        c.apply(Key::Cls);
        c.rcl(2);
        assert_eq!(x(&c), "7,");
    }

    #[test]
    fn entry_buffer_exp_sign_and_decimal() {
        let mut c = Calculator::new();
        keys(&mut c, "1,5e2");
        c.apply(Key::Enter);
        assert_eq!(x(&c), "150,");

        let mut c = Calculator::new();
        c.apply(Key::Exp);
        c.apply(Key::Digit(3));
        c.apply(Key::Enter);
        assert_eq!(x(&c), "1000,");

        let mut c = Calculator::new();
        keys(&mut c, "005");
        assert_eq!(x(&c), "5");
        c.apply(Key::Chs);
        assert_eq!(x(&c), "-5");
        keys(&mut c, ",20");
        assert_eq!(x(&c), "-5,20");
    }

    #[test]
    fn entry_digit_limits() {
        let mut c = Calculator::new();
        keys(&mut c, "12345678901234567890");
        assert_eq!(x(&c), "1234567890123456");
        keys(&mut c, "e12345");
        assert_eq!(x(&c), "1234567890123456e123");
    }

    #[test]
    fn fraction_dms_and_format() {
        let mut c = Calculator::new();
        keys(&mut c, "1,5");
        c.apply(Key::Enter);
        c.apply(Key::Fraction);
        assert_eq!(x(&c), "1 1/2");
        c.apply(Key::CycleFormat);
        assert_eq!(c.view(1).spec.notation, Notation::Fix);
        c.apply(Key::Undo);
        c.apply(Key::Undo);
        assert_eq!(x(&c), "1,5");

        keys(&mut c, "12,5");
        c.apply(Key::Enter);
        c.apply(Key::Dms);
        assert_eq!(x(&c), "12°30'00,00\"");
    }

    #[test]
    fn notation_and_digits_are_separate() {
        let mut c = Calculator::new();
        keys(&mut c, "5");
        c.apply(Key::Enter);
        c.set_digits(2);
        assert_eq!(x(&c), "5,");
        c.set_notation(Notation::Fix);
        assert_eq!(x(&c), "5,00");
        c.set_notation(Notation::Sci);
        assert_eq!(x(&c), "5,00e+00");
    }

    #[test]
    fn specific_error_messages() {
        let mut c = Calculator::new();
        keys(&mut c, "171");
        c.apply(Key::Factorial);
        assert_eq!(x(&c), "Estouro");

        let mut c = Calculator::new();
        keys(&mut c, "1e300");
        c.apply(Key::Enter);
        c.apply(Key::Enter);
        c.apply(Key::Mul);
        assert_eq!(x(&c), "Estouro");
        c.apply(Key::Backspace);
        assert_eq!(c.view(10).levels, ["1,e+300", "1,e+300"]);
    }

    #[test]
    fn huge_values_stay_short_in_fix_and_dms() {
        let mut c = Calculator::new();
        keys(&mut c, "1e300");
        c.apply(Key::Enter);
        c.set_notation(Notation::Fix);
        c.set_digits(2);
        assert_eq!(x(&c), "1,00e+300");
        c.apply(Key::Dms);
        assert!(x(&c).len() < 20, "{}", x(&c));
    }

    #[test]
    fn swap_and_drop() {
        let mut c = Calculator::new();
        keys(&mut c, "4");
        c.apply(Key::Enter);
        keys(&mut c, "9");
        c.apply(Key::Swap);
        assert_eq!(c.view(10).levels, ["4,", "9,"]);
        c.apply(Key::Drop);
        assert_eq!(c.view(10).levels, ["9,"]);
        keys(&mut c, "1");
        c.apply(Key::Drop);
        assert_eq!(c.view(10).entry, None);
        assert_eq!(c.view(10).levels, ["9,"]);
    }

    fn stack_of(values: &str) -> Calculator {
        let mut c = Calculator::new();
        for v in values.split(' ') {
            keys(&mut c, v);
            c.apply(Key::Enter);
        }
        c
    }

    #[test]
    fn level_operations() {
        // Pilha 1 2 3 4: X=4, Y=3, Z=2, nível 3 = 1.
        let mut c = stack_of("1 2 3 4");
        c.pick(2);
        assert_eq!(c.view(10).levels, ["2,", "4,", "3,", "2,", "1,"]);

        let mut c = stack_of("1 2 3 4");
        c.roll_to_x(3);
        assert_eq!(c.view(10).levels, ["1,", "4,", "3,", "2,"]);

        let mut c = stack_of("1 2 3 4");
        c.swap_with_x(2);
        assert_eq!(c.view(10).levels, ["2,", "3,", "4,", "1,"]);
        assert_eq!(y(&c), "3,");

        let mut c = stack_of("1 2 3 4");
        c.remove_level(1);
        assert_eq!(c.view(10).levels, ["4,", "2,", "1,"]);
        assert_eq!(c.level_text(0).as_deref(), Some("4"));
        c.apply(Key::Undo);
        assert_eq!(c.view(10).levels, ["4,", "3,", "2,", "1,"]);

        c.pick(9);
        assert_eq!(c.view(10).stack_size, 4);
    }

    #[test]
    fn level_operations_commit_open_entry() {
        let mut c = stack_of("1 2");
        keys(&mut c, "7");
        c.pick(1);
        assert_eq!(c.view(10).levels, ["1,", "7,", "2,", "1,"]);
        assert_eq!(c.view(10).entry, None);
    }

    #[test]
    fn constant_and_conversion() {
        let mut c = Calculator::new();
        keys(&mut c, "100");
        assert_eq!(
            c.convert_preview(Category::Temperature, 0, 1),
            Some(("100".into(), "212".into()))
        );
        c.convert_units(Category::Temperature, 0, 1);
        assert!((c.x_number() - 212.0).abs() < 1e-6);
        c.push_constant(5);
        assert!((c.x_number() - 9.80665).abs() < 1e-9);
        assert_eq!(c.view(10).stack_size, 2);
    }

    #[test]
    fn pi_key() {
        let mut c = Calculator::new();
        c.apply(Key::Pi);
        assert!(x(&c).starts_with("3,1415926535"));
    }

    #[test]
    fn paste_and_copy() {
        let mut c = Calculator::new();
        assert!(c.paste("3.5"));
        assert_eq!(x(&c), "3,5");
        c.apply(Key::Enter);
        assert_eq!(c.copy_text().as_deref(), Some("3,5"));
        assert!(!c.paste("abc"));
    }

    #[test]
    fn copy_follows_display_format() {
        let mut c = Calculator::new();
        keys(&mut c, "5");
        assert_eq!(c.copy_text().as_deref(), Some("5"));
        c.apply(Key::Enter);
        assert_eq!(c.copy_text().as_deref(), Some("5"));
        c.set_notation(Notation::Fix);
        c.set_digits(2);
        assert_eq!(c.copy_text().as_deref(), Some("5,00"));
        c.apply(Key::Enter);
        keys(&mut c, "0");
        c.apply(Key::Div);
        assert_eq!(c.copy_text(), None);
    }
}
