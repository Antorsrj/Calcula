//! Janela GTK4: visor da pilha à esquerda e painel de teclas recolhível à direita.

mod convert;
mod display;
mod keypad;
mod settings;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk::{Key as GdkKey, ModifierType};
use gtk4::gio::Cancellable;
use gtk4::prelude::*;
use gtk4::{
    glib, Application, ApplicationWindow, Box, Button, CssProvider, EventControllerKey, Grid,
    Label, Orientation, Popover, PropagationPhase, Separator, Window,
};

use crate::engine::{Calculator, Key};
use keypad::{Action, PAGES};
use settings::Settings;

const CSS: &str = include_str!("style.css");

pub struct App {
    calc: RefCell<Calculator>,
    window: ApplicationWindow,
    display: display::Display,
    keypad: keypad::Keypad,
    convert: convert::ConvertPanel,
    settings: RefCell<Settings>,
    /// Popovers abertos; enquanto houver algum, o teclado é dele.
    popups: Cell<u32>,
}

pub fn launch(application: &Application) {
    load_css();
    let settings = Settings::load();

    let window = ApplicationWindow::builder()
        .application(application)
        .title("Calcula")
        .build();
    window.set_size_request(320, 360);
    window.add_css_class("calcula");
    register_icons();
    window.set_icon_name(Some("dev.calcula.Calcula"));

    let display = display::build();
    let convert = convert::build();
    let keypad = keypad::build(&convert.root);

    let root = Box::new(Orientation::Horizontal, 0);
    root.append(&display.root);
    root.append(&Separator::new(Orientation::Vertical));
    root.append(&keypad.root);
    window.set_child(Some(&root));

    if PAGES.iter().any(|(name, _)| *name == settings.page) {
        keypad.stack.set_visible_child_name(&settings.page);
    }
    keypad.root.set_visible(!settings.collapsed);
    display.set_collapsed(settings.collapsed);
    let width = if settings.collapsed {
        settings.compact_width
    } else {
        settings.width
    };
    window.set_default_size(width, settings.height);

    let app = Rc::new(App {
        calc: RefCell::new(Calculator::new()),
        window: window.clone(),
        display,
        keypad,
        convert,
        settings: RefCell::new(settings),
        popups: Cell::new(0),
    });

    display::wire(&app);
    convert::wire(&app);
    for (button, action) in &app.keypad.buttons {
        let a = app.clone();
        let action = *action;
        button.connect_clicked(move |b| match action {
            Action::Key(key) => press(&a, key),
            Action::Store => open_registers(&a, b, true),
            Action::Recall => open_registers(&a, b, false),
        });
    }
    let a = app.clone();
    app.keypad
        .stack
        .connect_visible_child_name_notify(move |stack| {
            if let Some(name) = stack.visible_child_name() {
                a.settings.borrow_mut().page = name.to_string();
                if name == "conversao" {
                    a.convert.update(&a.calc.borrow());
                }
            }
        });
    let a = app.clone();
    window.connect_close_request(move |_| {
        remember_size(&a);
        a.settings.borrow().save();
        glib::Propagation::Proceed
    });

    attach_keys(&app);
    refresh(&app);
    window.present();
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(CSS);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

/// Ícones empacotados em `assets/icons` (desenvolvimento) e os do
/// tema do sistema (após `make install`).
fn register_icons() {
    let bundled = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    if !bundled.is_dir() {
        return;
    }
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::IconTheme::for_display(&display).add_search_path(bundled);
    }
}

fn press(app: &Rc<App>, key: Key) {
    app.calc.borrow_mut().apply(key);
    refresh(app);
}

fn refresh(app: &Rc<App>) {
    let view = app.calc.borrow().view(display::SHOWN_LEVELS);
    app.display.update(app, &view);
    // Só atualiza a prévia na aba visível — evita medir texto longo
    // da conversão a cada tecla e oscilar a largura do painel.
    if app.keypad.stack.visible_child_name().as_deref() == Some("conversao") {
        app.convert.update(&app.calc.borrow());
    }
}

fn popup(app: &Rc<App>, pop: &Popover) {
    app.popups.set(app.popups.get() + 1);
    let a = app.clone();
    pop.connect_closed(move |pop| {
        a.popups.set(a.popups.get().saturating_sub(1));
        let pop = pop.clone();
        glib::idle_add_local_once(move || pop.unparent());
    });
    pop.popup();
}

/// Guarda o tamanho atual no campo do modo em que a janela está.
fn remember_size(app: &App) {
    if app.window.is_maximized() {
        return;
    }
    let (w, h) = app.window.default_size();
    let mut s = app.settings.borrow_mut();
    if s.collapsed {
        s.compact_width = w;
    } else {
        s.width = w;
    }
    s.height = h;
}

fn toggle_panel(app: &Rc<App>) {
    remember_size(app);
    let collapsed = !app.settings.borrow().collapsed;
    app.settings.borrow_mut().collapsed = collapsed;
    app.keypad.root.set_visible(!collapsed);
    app.display.set_collapsed(collapsed);
    if !app.window.is_maximized() {
        let s = app.settings.borrow();
        let width = if collapsed { s.compact_width } else { s.width };
        app.window.set_default_size(width, s.height);
    }
}

fn show_page(app: &Rc<App>, name: &str) {
    if app.settings.borrow().collapsed {
        toggle_panel(app);
    }
    app.keypad.stack.set_visible_child_name(name);
}

fn copy_x(app: &App) {
    if let Some(text) = app.calc.borrow().copy_text() {
        app.window.clipboard().set_text(&text);
    }
}

fn paste_x(app: &Rc<App>) {
    let a = app.clone();
    app.window
        .clipboard()
        .read_text_async(None::<&Cancellable>, move |result| {
            if let Ok(Some(text)) = result {
                a.calc.borrow_mut().paste(text.as_str());
                refresh(&a);
            }
        });
}

fn open_about(app: &App) {
    let win = Window::builder()
        .transient_for(&app.window)
        .modal(true)
        .title("Sobre")
        .default_width(320)
        .build();
    let label = Label::new(Some(
        "Calcula\n\nCalculadora científica RPN para Linux.\n\n\
         Ctrl+1, Ctrl+2 e Ctrl+3 trocam o modo do teclado.\n\
         Ctrl+0 recolhe ou mostra o teclado.",
    ));
    label.set_margin_top(24);
    label.set_margin_bottom(24);
    label.set_margin_start(20);
    label.set_margin_end(20);
    win.set_child(Some(&label));
    win.present();
}

fn open_registers(app: &Rc<App>, anchor: &Button, store: bool) {
    let pop = Popover::new();
    pop.add_css_class("calcula-pop");
    pop.set_parent(anchor);
    let grid = Grid::new();
    grid.set_column_spacing(4);
    grid.set_row_spacing(4);
    grid.set_margin_top(8);
    grid.set_margin_bottom(8);
    grid.set_margin_start(8);
    grid.set_margin_end(8);
    let title = Label::new(Some(if store {
        "Guardar X no registrador"
    } else {
        "Recuperar do registrador"
    }));
    title.add_css_class("dialog-label");
    grid.attach(&title, 0, 0, 5, 1);
    for i in 0..10usize {
        let b = Button::with_label(&i.to_string());
        b.add_css_class("digit-key");
        b.set_can_focus(false);
        b.set_tooltip_text(Some(&format!("R{i} = {}", app.calc.borrow().register(i))));
        let a = app.clone();
        let p = pop.clone();
        b.connect_clicked(move |_| {
            if store {
                a.calc.borrow_mut().sto(i);
            } else {
                a.calc.borrow_mut().rcl(i);
            }
            refresh(&a);
            p.popdown();
        });
        grid.attach(&b, (i % 5) as i32, 1 + (i / 5) as i32, 1, 1);
    }
    pop.set_child(Some(&grid));
    popup(app, &pop);
}

fn attach_keys(app: &Rc<App>) {
    let controller = EventControllerKey::new();
    controller.set_propagation_phase(PropagationPhase::Capture);
    let a = app.clone();
    controller.connect_key_pressed(move |_, keyval, _, state| {
        if a.popups.get() > 0 {
            return glib::Propagation::Proceed;
        }
        match shortcut(keyval, state) {
            Some(Shortcut::Key(key)) => press(&a, key),
            Some(Shortcut::Copy) => copy_x(&a),
            Some(Shortcut::Paste) => paste_x(&a),
            Some(Shortcut::Page(name)) => show_page(&a, name),
            Some(Shortcut::TogglePanel) => toggle_panel(&a),
            None => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    app.window.add_controller(controller);
}

#[derive(Debug, PartialEq)]
enum Shortcut {
    Key(Key),
    Copy,
    Paste,
    Page(&'static str),
    TogglePanel,
}

/// O teclado numérico com NumLock desligado manda setas e Home/End.
/// Elas também viram dígitos, como numa calculadora de mesa.
const DIGIT_KEYS: [[GdkKey; 3]; 10] = [
    [GdkKey::_0, GdkKey::KP_0, GdkKey::KP_Insert],
    [GdkKey::_1, GdkKey::KP_1, GdkKey::KP_End],
    [GdkKey::_2, GdkKey::KP_2, GdkKey::KP_Down],
    [GdkKey::_3, GdkKey::KP_3, GdkKey::KP_Page_Down],
    [GdkKey::_4, GdkKey::KP_4, GdkKey::KP_Left],
    [GdkKey::_5, GdkKey::KP_5, GdkKey::KP_Begin],
    [GdkKey::_6, GdkKey::KP_6, GdkKey::KP_Right],
    [GdkKey::_7, GdkKey::KP_7, GdkKey::KP_Home],
    [GdkKey::_8, GdkKey::KP_8, GdkKey::KP_Up],
    [GdkKey::_9, GdkKey::KP_9, GdkKey::KP_Page_Up],
];

/// Letra minúscula, função sem Shift e função com Shift.
const LETTERS: &[(GdkKey, Key, Option<Key>)] = &[
    (GdkKey::s, Key::Sin, Some(Key::Asin)),
    (GdkKey::c, Key::Cos, Some(Key::Acos)),
    (GdkKey::t, Key::Tan, Some(Key::Atan)),
    (GdkKey::l, Key::Ln, Some(Key::ExpE)),
    (GdkKey::n, Key::Log, Some(Key::TenPow)),
    (GdkKey::q, Key::Sqrt, Some(Key::Square)),
    (GdkKey::r, Key::Recip, None),
    (GdkKey::p, Key::Pi, None),
    (GdkKey::x, Key::Swap, Some(Key::LastX)),
    (GdkKey::e, Key::Exp, Some(Key::EulerE)),
    (GdkKey::u, Key::Undo, None),
    (GdkKey::a, Key::Ans, None),
    (GdkKey::m, Key::Mod, None),
    (GdkKey::d, Key::CycleAngle, None),
    (GdkKey::f, Key::CycleFormat, None),
];

const SYMBOLS: &[(GdkKey, Key)] = &[
    (GdkKey::Return, Key::Enter),
    (GdkKey::KP_Enter, Key::Enter),
    (GdkKey::ISO_Enter, Key::Enter),
    (GdkKey::BackSpace, Key::Backspace),
    (GdkKey::Escape, Key::ClearEntry),
    (GdkKey::Delete, Key::Drop),
    (GdkKey::plus, Key::Add),
    (GdkKey::KP_Add, Key::Add),
    (GdkKey::minus, Key::Sub),
    (GdkKey::KP_Subtract, Key::Sub),
    (GdkKey::asterisk, Key::Mul),
    (GdkKey::KP_Multiply, Key::Mul),
    (GdkKey::slash, Key::Div),
    (GdkKey::KP_Divide, Key::Div),
    (GdkKey::percent, Key::Percent),
    (GdkKey::asciicircum, Key::Pow),
    (GdkKey::dead_circumflex, Key::Pow),
    (GdkKey::exclam, Key::Factorial),
    (GdkKey::comma, Key::Decimal),
    (GdkKey::period, Key::Decimal),
    (GdkKey::KP_Decimal, Key::Decimal),
    (GdkKey::KP_Separator, Key::Decimal),
    (GdkKey::KP_Delete, Key::Decimal),
];

fn shortcut(keyval: GdkKey, state: ModifierType) -> Option<Shortcut> {
    if state.intersects(ModifierType::ALT_MASK | ModifierType::SUPER_MASK) {
        return None;
    }
    let lower = keyval.to_lower();
    if state.contains(ModifierType::CONTROL_MASK) {
        let pages = [GdkKey::_1, GdkKey::_2, GdkKey::_3];
        if let Some(i) = pages.iter().position(|k| *k == keyval) {
            return Some(Shortcut::Page(PAGES[i].0));
        }
        return [
            (GdkKey::c, Shortcut::Copy),
            (GdkKey::v, Shortcut::Paste),
            (GdkKey::z, Shortcut::Key(Key::Undo)),
            (GdkKey::BackSpace, Shortcut::Key(Key::Cls)),
            (GdkKey::_0, Shortcut::TogglePanel),
        ]
        .into_iter()
        .find(|(k, _)| *k == lower)
        .map(|(_, s)| s);
    }
    map_key(keyval, state.contains(ModifierType::SHIFT_MASK)).map(Shortcut::Key)
}

fn map_key(keyval: GdkKey, shift: bool) -> Option<Key> {
    if let Some(d) = DIGIT_KEYS.iter().position(|keys| keys.contains(&keyval)) {
        return Some(Key::Digit(d as u8));
    }
    if let Some((_, key)) = SYMBOLS.iter().find(|(k, _)| *k == keyval) {
        return Some(*key);
    }
    let lower = keyval.to_lower();
    let (_, plain, shifted) = LETTERS.iter().find(|(k, _, _)| *k == lower)?;
    if shift {
        *shifted
    } else {
        Some(*plain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ModifierType = ModifierType::empty();

    #[test]
    fn digits_from_main_row_and_keypad() {
        assert_eq!(map_key(GdkKey::_7, false), Some(Key::Digit(7)));
        assert_eq!(map_key(GdkKey::KP_7, false), Some(Key::Digit(7)));
        assert_eq!(map_key(GdkKey::KP_Home, false), Some(Key::Digit(7)));
        assert_eq!(map_key(GdkKey::KP_Insert, false), Some(Key::Digit(0)));
        assert_eq!(map_key(GdkKey::KP_Delete, false), Some(Key::Decimal));
    }

    #[test]
    fn letters_with_and_without_shift() {
        assert_eq!(map_key(GdkKey::s, false), Some(Key::Sin));
        assert_eq!(map_key(GdkKey::S, true), Some(Key::Asin));
        // Caps Lock manda a letra maiúscula sem Shift.
        assert_eq!(map_key(GdkKey::S, false), Some(Key::Sin));
        assert_eq!(map_key(GdkKey::E, true), Some(Key::EulerE));
        assert_eq!(map_key(GdkKey::e, false), Some(Key::Exp));
        assert_eq!(map_key(GdkKey::R, true), None);
    }

    #[test]
    fn rpn_and_symbol_keys() {
        assert_eq!(map_key(GdkKey::Return, false), Some(Key::Enter));
        assert_eq!(map_key(GdkKey::KP_Enter, false), Some(Key::Enter));
        assert_eq!(map_key(GdkKey::period, false), Some(Key::Decimal));
        assert_eq!(map_key(GdkKey::plus, true), Some(Key::Add));
        assert_eq!(map_key(GdkKey::exclam, true), Some(Key::Factorial));
        assert_eq!(map_key(GdkKey::dead_circumflex, false), Some(Key::Pow));
        assert_eq!(map_key(GdkKey::Delete, false), Some(Key::Drop));
        assert_eq!(map_key(GdkKey::F5, false), None);
    }

    #[test]
    fn control_and_modifier_shortcuts() {
        let ctrl = ModifierType::CONTROL_MASK;
        assert_eq!(shortcut(GdkKey::c, ctrl), Some(Shortcut::Copy));
        assert_eq!(shortcut(GdkKey::z, ctrl), Some(Shortcut::Key(Key::Undo)));
        assert_eq!(
            shortcut(GdkKey::BackSpace, ctrl),
            Some(Shortcut::Key(Key::Cls))
        );
        assert_eq!(
            shortcut(GdkKey::_2, ctrl),
            Some(Shortcut::Page("cientifico"))
        );
        assert_eq!(shortcut(GdkKey::_0, ctrl), Some(Shortcut::TogglePanel));
        assert_eq!(shortcut(GdkKey::s, ModifierType::ALT_MASK), None);
        assert_eq!(shortcut(GdkKey::c, NONE), Some(Shortcut::Key(Key::Cos)));
    }
}
