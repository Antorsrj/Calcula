//! Aba de conversão: unidades sempre à vista e constantes físicas.

use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    Align, Box, Button, DropDown, Label, ListBox, ListBoxRow, Orientation, PolicyType,
    ScrolledWindow, StringList, INVALID_LIST_POSITION,
};

use super::{refresh, App};
use crate::engine::{unit_labels, Calculator, Category, CONSTANTS};

pub struct ConvertPanel {
    pub root: Box,
    category: DropDown,
    from: DropDown,
    to: DropDown,
    swap: Button,
    apply: Button,
    preview: Label,
    constants: ListBox,
}

pub fn build() -> ConvertPanel {
    let root = Box::new(Orientation::Vertical, 6);
    root.add_css_class("convert-page");
    root.set_size_request(380, -1);

    let names: Vec<&str> = Category::all().iter().map(|c| c.label()).collect();
    let category = DropDown::from_strings(&names);
    let from = DropDown::from_strings(&[]);
    let to = DropDown::from_strings(&[]);
    fill_units(&from, &to, Category::Length);

    root.append(&caption("Categoria"));
    root.append(&category);

    let units = Box::new(Orientation::Horizontal, 6);
    let from_col = Box::new(Orientation::Vertical, 4);
    from_col.append(&caption("De"));
    from_col.append(&from);
    from_col.set_hexpand(true);
    let to_col = Box::new(Orientation::Vertical, 4);
    to_col.append(&caption("Para"));
    to_col.append(&to);
    to_col.set_hexpand(true);
    let swap = Button::with_label("⇄");
    swap.add_css_class("key");
    swap.set_valign(Align::End);
    swap.set_tooltip_text(Some("Inverter as unidades"));
    swap.set_can_focus(false);
    units.append(&from_col);
    units.append(&swap);
    units.append(&to_col);
    root.append(&units);

    let preview = Label::new(None);
    preview.add_css_class("convert-preview");
    preview.set_wrap(true);
    preview.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    preview.set_lines(2);
    preview.set_max_width_chars(36);
    preview.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    preview.set_xalign(0.0);
    preview.set_valign(Align::Start);
    preview.set_height_request(48);
    root.append(&preview);

    let apply = Button::with_label("Converter X");
    apply.add_css_class("key");
    apply.add_css_class("enter");
    apply.set_can_focus(false);
    root.append(&apply);

    let title = caption("Constantes (clique para empurrar na pilha)");
    title.set_margin_top(10);
    root.append(&title);
    let constants = ListBox::new();
    constants.add_css_class("constants");
    for c in CONSTANTS {
        let row = Box::new(Orientation::Horizontal, 8);
        let symbol = Label::new(Some(c.symbol));
        symbol.add_css_class("constant-symbol");
        symbol.set_width_chars(3);
        let name = Label::new(Some(c.name));
        name.set_hexpand(true);
        name.set_xalign(0.0);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        row.append(&symbol);
        row.append(&name);
        let item = ListBoxRow::new();
        item.set_child(Some(&row));
        item.set_tooltip_text(Some(&format!("{} = {:e}", c.name, c.value)));
        constants.append(&item);
    }
    let scroll = ScrolledWindow::new();
    scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&constants));
    root.append(&scroll);

    ConvertPanel {
        root,
        category,
        from,
        to,
        swap,
        apply,
        preview,
        constants,
    }
}

fn caption(text: &str) -> Label {
    let l = Label::new(Some(text));
    l.add_css_class("dialog-label");
    l.set_halign(Align::Start);
    l
}

fn fill_units(from: &DropDown, to: &DropDown, cat: Category) {
    let labels = unit_labels(cat);
    from.set_model(Some(&StringList::new(&labels)));
    to.set_model(Some(&StringList::new(&labels)));
    from.set_selected(0);
    to.set_selected(if labels.len() > 1 { 1 } else { 0 });
}

pub fn wire(app: &Rc<App>) {
    let p = &app.convert;

    let a = app.clone();
    p.category.connect_selected_notify(move |dd| {
        if let Some(cat) = Category::from_index(dd.selected() as usize) {
            fill_units(&a.convert.from, &a.convert.to, cat);
            a.convert.update(&a.calc.borrow());
        }
    });
    for dd in [&p.from, &p.to] {
        let a = app.clone();
        dd.connect_selected_notify(move |_| a.convert.update(&a.calc.borrow()));
    }

    let a = app.clone();
    p.swap.connect_clicked(move |_| {
        let (from, to) = (a.convert.from.selected(), a.convert.to.selected());
        a.convert.from.set_selected(to);
        a.convert.to.set_selected(from);
    });

    let a = app.clone();
    p.apply.connect_clicked(move |_| {
        if let Some((cat, from, to)) = a.convert.selection() {
            a.calc.borrow_mut().convert_units(cat, from, to);
            refresh(&a);
        }
    });

    let a = app.clone();
    p.constants.connect_row_activated(move |_, row| {
        if let Ok(index) = usize::try_from(row.index()) {
            a.calc.borrow_mut().push_constant(index);
            refresh(&a);
        }
    });
}

impl ConvertPanel {
    fn selection(&self) -> Option<(Category, usize, usize)> {
        let cat = Category::from_index(self.category.selected() as usize)?;
        let (from, to) = (self.from.selected(), self.to.selected());
        if from == INVALID_LIST_POSITION || to == INVALID_LIST_POSITION {
            return None;
        }
        Some((cat, from as usize, to as usize))
    }

    pub fn update(&self, calc: &Calculator) {
        let Some((cat, from, to)) = self.selection() else {
            self.preview.set_text("");
            return;
        };
        let labels = unit_labels(cat);
        let text = match calc.convert_preview(cat, from, to) {
            Some((value, result)) => format!("{value} {} = {result} {}", labels[from], labels[to]),
            None => "Não dá para converter esse valor".into(),
        };
        self.preview.set_text(&text);
    }
}
