//! Visor à esquerda: status clicável, pilha rolável e linha de entrada.

use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    gdk, glib, Align, Box, Button, GestureClick, Grid, Label, Orientation, PolicyType, Popover,
    ScrolledWindow,
};

use super::{copy_x, open_about, paste_x, popup, press, refresh, toggle_panel, App};
use crate::engine::{Key, Notation, View};

/// Quantos níveis do topo o visor desenha; os demais entram só na contagem.
pub const SHOWN_LEVELS: usize = 200;

pub struct Display {
    pub root: Box,
    angle: Button,
    format: Button,
    fraction: Button,
    dms: Button,
    memory: Button,
    count: Label,
    menu: Button,
    toggle: Button,
    list: Box,
    entry: Label,
}

pub fn build() -> Display {
    let root = Box::new(Orientation::Vertical, 0);
    root.add_css_class("display-frame");
    root.set_hexpand(true);
    root.set_vexpand(true);

    let status = Box::new(Orientation::Horizontal, 2);
    status.add_css_class("status-bar");
    let angle = status_button("DEG", "Modo de ângulo (D)");
    let format = status_button("ALL", "Formato dos números (F)");
    // ALL / FIX n / SCI n / ENG n — evita a barra de status oscilar.
    format.set_width_request(56);
    let fraction = status_button("a b/c", "Mostrar como fração");
    let dms = status_button("°′″", "Mostrar em graus, minutos e segundos");
    let memory = status_button("M", "");
    let count = Label::new(Some("STACK: 0"));
    count.add_css_class("status-label");
    count.set_hexpand(true);
    count.set_halign(Align::End);
    let menu = status_button("⋯", "Menu");
    let toggle = status_button("⟩", "Recolher o teclado (Ctrl+0)");
    for w in [&angle, &format, &fraction, &dms, &memory] {
        status.append(w);
    }
    status.append(&count);
    status.append(&menu);
    status.append(&toggle);
    root.append(&status);

    let list = Box::new(Orientation::Vertical, 0);
    list.set_valign(Align::End);
    list.add_css_class("stack-list");
    let scroller = ScrolledWindow::new();
    // Sem barra horizontal: os valores já têm ellipsize. Sem propagar
    // a largura natural, números longos não empurram o teclado.
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_propagate_natural_width(false);
    scroller.set_hexpand(true);
    scroller.set_vexpand(true);
    scroller.set_child(Some(&list));
    let adj = scroller.vadjustment();
    adj.connect_upper_notify(stick_to_bottom);
    adj.connect_page_size_notify(stick_to_bottom);
    root.append(&scroller);

    let entry = Label::new(None);
    entry.add_css_class("entry-line");
    entry.set_xalign(1.0);
    entry.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
    root.append(&entry);

    Display {
        root,
        angle,
        format,
        fraction,
        dms,
        memory,
        count,
        menu,
        toggle,
        list,
        entry,
    }
}

fn stick_to_bottom(adj: &gtk4::Adjustment) {
    adj.set_value(adj.upper() - adj.page_size());
}

fn status_button(text: &str, tooltip: &str) -> Button {
    let b = Button::with_label(text);
    b.add_css_class("status-btn");
    b.set_can_focus(false);
    b.set_focus_on_click(false);
    if !tooltip.is_empty() {
        b.set_tooltip_text(Some(tooltip));
    }
    b
}

pub fn wire(app: &Rc<App>) {
    let d = &app.display;
    let on = |button: &Button, key: Key| {
        let app = app.clone();
        button.connect_clicked(move |_| press(&app, key));
    };
    on(&d.angle, Key::CycleAngle);
    on(&d.fraction, Key::Fraction);
    on(&d.dms, Key::Dms);
    on(&d.memory, Key::Mr);

    let a = app.clone();
    d.format.connect_clicked(move |b| open_format(&a, b));
    let a = app.clone();
    d.menu.connect_clicked(move |b| open_menu(&a, b));
    let a = app.clone();
    d.toggle.connect_clicked(move |_| toggle_panel(&a));
}

impl Display {
    pub fn set_collapsed(&self, collapsed: bool) {
        self.toggle.set_label(if collapsed { "⟨" } else { "⟩" });
        self.toggle.set_tooltip_text(Some(if collapsed {
            "Mostrar o teclado (Ctrl+0)"
        } else {
            "Recolher o teclado (Ctrl+0)"
        }));
    }

    pub fn update(&self, app: &Rc<App>, view: &View) {
        self.angle.set_label(view.angle.label());
        self.format.set_label(&view.spec.status_label());
        set_class(&self.fraction, "on", view.spec.fraction);
        set_class(&self.dms, "on", view.spec.dms);
        self.memory.set_visible(view.memory != 0.0);
        self.memory
            .set_tooltip_text(Some(&format!("Memória: {}  (clique para MR)", view.memory)));
        self.count.set_text(&format!("STACK: {}", view.stack_size));

        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let hidden = view.stack_size.saturating_sub(view.levels.len());
        if hidden > 0 {
            let more = Label::new(Some(&format!("… mais {hidden} níveis")));
            more.add_css_class("more-levels");
            self.list.append(&more);
        }
        if view.levels.is_empty() {
            let empty = Label::new(Some("Pilha vazia"));
            empty.add_css_class("more-levels");
            self.list.append(&empty);
        }
        for (level, text) in view.levels.iter().enumerate().rev() {
            self.list.append(&self.row(app, level, text));
        }

        match (view.error, &view.entry) {
            (Some(msg), _) => self.entry.set_text(msg),
            (None, Some(buf)) => self.entry.set_text(&format!("{buf}_")),
            (None, None) => self.entry.set_text(""),
        }
        set_class(&self.entry, "error", view.error.is_some());
    }

    fn row(&self, app: &Rc<App>, level: usize, text: &str) -> Box {
        let row = Box::new(Orientation::Horizontal, 8);
        row.add_css_class("stack-row");
        if level == 0 {
            row.add_css_class("x-row");
        }
        row.set_tooltip_text(Some("Clique: copiar para X · Botão direito: mais opções"));
        let name = Label::new(Some(&level_name(level)));
        name.add_css_class("reg-label");
        let value = Label::new(Some(text));
        value.add_css_class("reg-value");
        value.set_hexpand(true);
        value.set_xalign(1.0);
        value.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
        row.append(&name);
        row.append(&value);

        let click = GestureClick::new();
        click.set_button(0);
        let app = app.clone();
        let list = self.list.clone();
        let target = row.clone();
        click.connect_released(move |gesture, _, x, y| match gesture.current_button() {
            gdk::BUTTON_PRIMARY => {
                let app = app.clone();
                glib::idle_add_local_once(move || {
                    app.calc.borrow_mut().pick(level);
                    refresh(&app);
                });
            }
            gdk::BUTTON_SECONDARY => {
                let point = target.translate_coordinates(&list, x, y).unwrap_or((x, y));
                open_level_menu(&app, &list, point, level);
            }
            _ => {}
        });
        row.add_controller(click);
        row
    }
}

fn level_name(level: usize) -> String {
    match level {
        0 => "X:".into(),
        1 => "Y:".into(),
        2 => "Z:".into(),
        n => format!("{}:", n + 1),
    }
}

fn set_class(widget: &impl IsA<gtk4::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

fn new_popover(parent: &impl IsA<gtk4::Widget>) -> Popover {
    let pop = Popover::new();
    pop.add_css_class("calcula-pop");
    pop.set_parent(parent);
    pop
}

fn menu_item(pop: &Popover, list: &Box, text: &str, action: impl Fn() + 'static) {
    let b = Button::with_label(text);
    b.add_css_class("menu-item");
    b.set_can_focus(false);
    if let Some(label) = b.child().and_downcast::<Label>() {
        label.set_xalign(0.0);
    }
    let pop = pop.clone();
    b.connect_clicked(move |_| {
        pop.popdown();
        action();
    });
    list.append(&b);
}

fn open_level_menu(app: &Rc<App>, list: &Box, (x, y): (f64, f64), level: usize) {
    let pop = new_popover(list);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    let items = Box::new(Orientation::Vertical, 0);
    let act = |f: fn(&mut crate::engine::Calculator, usize)| {
        let app = app.clone();
        move || {
            f(&mut app.calc.borrow_mut(), level);
            refresh(&app);
        }
    };
    let a = app.clone();
    menu_item(&pop, &items, "Copiar", move || {
        if let Some(text) = a.calc.borrow().level_text(level) {
            a.window.clipboard().set_text(&text);
        }
    });
    menu_item(&pop, &items, "Copiar para X", act(|c, l| c.pick(l)));
    if level > 0 {
        menu_item(&pop, &items, "Mover para X", act(|c, l| c.roll_to_x(l)));
        menu_item(&pop, &items, "Trocar com X", act(|c, l| c.swap_with_x(l)));
    }
    menu_item(&pop, &items, "Apagar", act(|c, l| c.remove_level(l)));
    pop.set_child(Some(&items));
    popup(app, &pop);
}

fn open_format(app: &Rc<App>, anchor: &Button) {
    let pop = new_popover(anchor);
    let content = Box::new(Orientation::Vertical, 8);
    content.set_margin_top(8);
    content.set_margin_bottom(8);
    content.set_margin_start(8);
    content.set_margin_end(8);

    let spec = app.calc.borrow().view(0).spec;
    let notations = Box::new(Orientation::Horizontal, 4);
    let mut buttons = Vec::new();
    for (label, notation) in [
        ("ALL", Notation::All),
        ("FIX", Notation::Fix),
        ("SCI", Notation::Sci),
        ("ENG", Notation::Eng),
    ] {
        let b = Button::with_label(label);
        b.add_css_class("digit-key");
        b.set_can_focus(false);
        set_class(&b, "on", spec.notation == notation);
        notations.append(&b);
        buttons.push((b, notation));
    }
    let buttons = Rc::new(buttons);
    for (b, notation) in buttons.iter() {
        let app = app.clone();
        let all = buttons.clone();
        let notation = *notation;
        b.connect_clicked(move |_| {
            app.calc.borrow_mut().set_notation(notation);
            for (other, n) in all.iter() {
                set_class(other, "on", *n == notation);
            }
            refresh(&app);
        });
    }
    content.append(&notations);

    let caption = Label::new(Some("Casas decimais (FIX, SCI, ENG)"));
    caption.add_css_class("dialog-label");
    caption.set_halign(Align::Start);
    content.append(&caption);
    let digits = Grid::new();
    digits.set_column_spacing(4);
    digits.set_row_spacing(4);
    for d in 0..10u8 {
        let b = Button::with_label(&d.to_string());
        b.add_css_class("digit-key");
        b.set_can_focus(false);
        set_class(&b, "on", spec.digits == d);
        let app = app.clone();
        let pop = pop.clone();
        b.connect_clicked(move |_| {
            app.calc.borrow_mut().set_digits(d);
            refresh(&app);
            pop.popdown();
        });
        digits.attach(&b, i32::from(d % 5), i32::from(d / 5), 1, 1);
    }
    content.append(&digits);
    pop.set_child(Some(&content));
    popup(app, &pop);
}

fn open_menu(app: &Rc<App>, anchor: &Button) {
    let pop = new_popover(anchor);
    let items = Box::new(Orientation::Vertical, 0);
    let a = app.clone();
    menu_item(&pop, &items, "Copiar X  (Ctrl+C)", move || copy_x(&a));
    let a = app.clone();
    menu_item(&pop, &items, "Colar  (Ctrl+V)", move || paste_x(&a));
    let a = app.clone();
    menu_item(&pop, &items, "Sobre", move || open_about(&a));
    let a = app.clone();
    menu_item(&pop, &items, "Sair", move || a.window.close());
    pop.set_child(Some(&items));
    popup(app, &pop);
}
