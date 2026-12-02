//! Preferências da janela, gravadas em ~/.config/calcula/settings.ini.

use std::path::PathBuf;

use gtk4::glib;

pub struct Settings {
    pub width: i32,
    pub height: i32,
    pub compact_width: i32,
    pub page: String,
    pub collapsed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: 820,
            height: 640,
            compact_width: 360,
            page: "basico".into(),
            collapsed: false,
        }
    }
}

const GROUP: &str = "janela";

fn path() -> PathBuf {
    glib::user_config_dir().join("calcula").join("settings.ini")
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Self::default();
        let file = glib::KeyFile::new();
        if file
            .load_from_file(path(), glib::KeyFileFlags::NONE)
            .is_err()
        {
            return s;
        }
        let int = |key: &str, min: i32| file.integer(GROUP, key).ok().filter(|v| *v >= min);
        if let Some(v) = int("largura", 320) {
            s.width = v;
        }
        if let Some(v) = int("altura", 360) {
            s.height = v;
        }
        if let Some(v) = int("largura_compacta", 280) {
            s.compact_width = v;
        }
        if let Ok(v) = file.string(GROUP, "modo") {
            s.page = v.to_string();
        }
        if let Ok(v) = file.boolean(GROUP, "recolhido") {
            s.collapsed = v;
        }
        s
    }

    pub fn save(&self) {
        let file = glib::KeyFile::new();
        file.set_integer(GROUP, "largura", self.width);
        file.set_integer(GROUP, "altura", self.height);
        file.set_integer(GROUP, "largura_compacta", self.compact_width);
        file.set_string(GROUP, "modo", &self.page);
        file.set_boolean(GROUP, "recolhido", self.collapsed);
        let path = path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = file.save_to_file(&path) {
            eprintln!("calcula: não foi possível salvar {}: {e}", path.display());
        }
    }
}
