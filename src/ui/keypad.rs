//! Painel recolhível à direita, com uma aba por modo.

use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Grid, Label, Orientation, Overlay, Stack, StackSwitcher, Widget};

use crate::engine::Key;

#[derive(Clone, Copy)]
pub enum Action {
    Key(Key),
    Store,
    Recall,
}

pub struct Keypad {
    pub root: Box,
    pub stack: Stack,
    pub buttons: Vec<(Button, Action)>,
}

pub const PAGES: [(&str, &str); 3] = [
    ("basico", "Básico"),
    ("cientifico", "Científico"),
    ("conversao", "Conversão"),
];

#[derive(Clone, Copy)]
struct Cell {
    text: &'static str,
    hint: &'static str,
    action: Action,
    class: &'static str,
    span: i32,
}

const fn k(text: &'static str, hint: &'static str, key: Key) -> Cell {
    Cell {
        text,
        hint,
        action: Action::Key(key),
        class: "",
        span: 1,
    }
}

impl Cell {
    const fn class(mut self, class: &'static str) -> Self {
        self.class = class;
        self
    }

    const fn span(mut self, span: i32) -> Self {
        self.span = span;
        self
    }
}

const fn digit(n: u8, text: &'static str) -> Cell {
    k(text, "", Key::Digit(n))
}

const STO: Cell = Cell {
    text: "STO",
    hint: "",
    action: Action::Store,
    class: "mem",
    span: 1,
};

const RCL: Cell = Cell {
    text: "RCL",
    hint: "",
    action: Action::Recall,
    class: "mem",
    span: 1,
};

// As dicas no canto dos botões precisam bater com `map_key` em ui/mod.rs.

const NUMERIC: &[&[Cell]] = &[
    &[
        digit(7, "7"),
        digit(8, "8"),
        digit(9, "9"),
        k("÷", "/", Key::Div).class("op"),
        k("⌫", "", Key::Backspace).class("backspace"),
    ],
    &[
        digit(4, "4"),
        digit(5, "5"),
        digit(6, "6"),
        k("×", "*", Key::Mul).class("op"),
        k("±", "", Key::Chs),
    ],
    &[
        digit(1, "1"),
        digit(2, "2"),
        digit(3, "3"),
        k("−", "-", Key::Sub).class("op"),
        k("EXP", "E", Key::Exp),
    ],
    &[
        digit(0, "0"),
        k(",", ".", Key::Decimal),
        k("ENTER", "", Key::Enter).class("enter").span(2),
        k("+", "", Key::Add).class("op"),
    ],
];

const BASIC: &[&[Cell]] = &[
    &[
        k("MS", "", Key::Ms).class("mem"),
        k("MR", "", Key::Mr).class("mem"),
        k("M+", "", Key::Mplus).class("mem"),
        k("M−", "", Key::Mminus).class("mem"),
        k("UNDO", "U", Key::Undo),
    ],
    &[
        k("√x", "Q", Key::Sqrt),
        k("yˣ", "^", Key::Pow),
        k("x²", "⇧Q", Key::Square),
        k("1/x", "R", Key::Recip),
        k("LAST x", "⇧X", Key::LastX).class("small"),
    ],
    &[
        k("%", "%", Key::Percent),
        k("Δ%", "", Key::DeltaPercent),
        k("X↔Y", "X", Key::Swap).class("stackop"),
        k("DROP", "Del", Key::Drop).class("stackop"),
        k("CLS", "Ctrl+⌫", Key::Cls).class("stackop"),
    ],
];

const SCIENTIFIC: &[&[Cell]] = &[
    &[
        k("sin", "S", Key::Sin),
        k("cos", "C", Key::Cos),
        k("tan", "T", Key::Tan),
        k("sinh", "", Key::Sinh),
        k("cosh", "", Key::Cosh),
        k("tanh", "", Key::Tanh),
    ],
    &[
        k("sin⁻¹", "⇧S", Key::Asin),
        k("cos⁻¹", "⇧C", Key::Acos),
        k("tan⁻¹", "⇧T", Key::Atan),
        k("sinh⁻¹", "", Key::Asinh).class("small"),
        k("cosh⁻¹", "", Key::Acosh).class("small"),
        k("tanh⁻¹", "", Key::Atanh).class("small"),
    ],
    &[
        k("ln", "L", Key::Ln),
        k("log", "N", Key::Log),
        k("eˣ", "⇧L", Key::ExpE),
        k("10ˣ", "⇧N", Key::TenPow),
        k("π", "P", Key::Pi),
        k("e", "⇧E", Key::EulerE),
    ],
    &[
        k("√x", "Q", Key::Sqrt),
        k("³√x", "", Key::Cbrt),
        k("ˣ√y", "", Key::YRoot),
        k("yˣ", "^", Key::Pow),
        k("x²", "⇧Q", Key::Square),
        k("x³", "", Key::Cube),
    ],
    &[
        k("1/x", "R", Key::Recip),
        k("n!", "!", Key::Factorial),
        k("nCr", "", Key::Ncr),
        k("nPr", "", Key::Npr),
        k("MOD", "M", Key::Mod),
        k("Δ%", "", Key::DeltaPercent),
    ],
    &[
        k("%", "%", Key::Percent),
        k("a b/c", "", Key::Fraction).class("small"),
        k("°′″", "", Key::Dms),
        k("DRG▶", "", Key::ConvertAngle).class("small"),
        STO,
        RCL,
    ],
    &[
        k("MS", "", Key::Ms).class("mem"),
        k("MR", "", Key::Mr).class("mem"),
        k("M+", "", Key::Mplus).class("mem"),
        k("M−", "", Key::Mminus).class("mem"),
        k("X↔Y", "X", Key::Swap).class("stackop"),
        k("DROP", "Del", Key::Drop).class("stackop"),
    ],
    &[
        k("LAST x", "⇧X", Key::LastX).class("small"),
        k("ANS", "A", Key::Ans),
        k("UNDO", "U", Key::Undo),
        k("CLS", "Ctrl+⌫", Key::Cls).class("stackop"),
        k("DRG", "D", Key::CycleAngle),
        k("FSE", "F", Key::CycleFormat),
    ],
];

/// Largura fixa do painel. Sem teto, a prévia de conversão e rótulos
/// longos mudam a largura natural e comprimem o visor a cada conta.
const WIDTH: i32 = 380;

pub fn build(convert_page: &impl IsA<Widget>) -> Keypad {
    let mut buttons = Vec::new();

    let stack = Stack::new();
    stack.set_vexpand(true);
    stack.set_hexpand(true);
    // Todas as abas pedem o mesmo tamanho; o painel não “pula” ao trocar.
    stack.set_hhomogeneous(true);
    stack.set_vhomogeneous(true);
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);

    let basic = page(&[BASIC, NUMERIC], &mut buttons);
    let scientific = page(&[SCIENTIFIC, NUMERIC], &mut buttons);
    let pages: [&Widget; 3] = [
        basic.upcast_ref(),
        scientific.upcast_ref(),
        convert_page.upcast_ref(),
    ];
    for ((name, title), widget) in PAGES.iter().zip(pages) {
        stack.add_titled(widget, Some(name), title);
    }

    let switcher = StackSwitcher::new();
    switcher.set_stack(Some(&stack));
    switcher.set_halign(Align::Center);
    switcher.add_css_class("mode-switcher");

    let root = Box::new(Orientation::Vertical, 8);
    root.add_css_class("keypad");
    root.set_size_request(WIDTH, -1);
    root.set_hexpand(false);
    root.set_overflow(gtk4::Overflow::Hidden);
    root.append(&switcher);
    root.append(&stack);

    Keypad {
        root,
        stack,
        buttons,
    }
}

fn page(blocks: &[&[&[Cell]]], buttons: &mut Vec<(Button, Action)>) -> Box {
    let page = Box::new(Orientation::Vertical, 10);
    page.set_size_request(WIDTH, -1);
    for rows in blocks {
        page.append(&grid(rows, buttons));
    }
    page
}

fn grid(rows: &[&[Cell]], buttons: &mut Vec<(Button, Action)>) -> Grid {
    let grid = Grid::new();
    grid.set_column_homogeneous(true);
    grid.set_row_homogeneous(true);
    grid.set_column_spacing(5);
    grid.set_row_spacing(5);
    grid.set_vexpand(true);
    for (r, row) in rows.iter().enumerate() {
        let mut col = 0;
        for cell in row.iter() {
            let button = key_button(cell);
            grid.attach(&button, col, r as i32, cell.span, 1);
            buttons.push((button, cell.action));
            col += cell.span;
        }
    }
    grid
}

fn key_button(cell: &Cell) -> Button {
    let overlay = Overlay::new();
    let label = Label::new(Some(cell.text));
    // Limita a largura natural: senão o grid científico estica o painel.
    label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    label.set_max_width_chars(6);
    overlay.set_child(Some(&label));
    if !cell.hint.is_empty() {
        let hint = Label::new(Some(cell.hint));
        hint.add_css_class("hint");
        hint.set_halign(Align::End);
        hint.set_valign(Align::Start);
        overlay.add_overlay(&hint);
    }
    let button = Button::new();
    button.set_child(Some(&overlay));
    button.add_css_class("key");
    if !cell.class.is_empty() {
        button.add_css_class(cell.class);
    }
    button.set_hexpand(true);
    button.set_vexpand(true);
    button.set_can_focus(false);
    button.set_focus_on_click(false);
    button.update_property(&[gtk4::accessible::Property::Label(cell.text)]);
    if !cell.hint.is_empty() {
        button.set_tooltip_text(Some(&format!("Atalho: {}", cell.hint)));
    }
    button
}
