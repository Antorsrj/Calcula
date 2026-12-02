mod engine;
mod ui;

use gtk4::prelude::*;

fn main() -> gtk4::glib::ExitCode {
    quiet_dead_a11y_bus();

    let app = gtk4::Application::builder()
        .application_id("dev.calcula.Calcula")
        .build();
    app.connect_activate(ui::launch);
    app.run()
}

/// Se o at-spi do sistema está parado, o GTK emite CRITICAL a cada
/// abertura. Desliga a acessibilidade só nesse caso; quem exportar
/// GTK_A11Y continua no comando.
fn quiet_dead_a11y_bus() {
    if std::env::var_os("GTK_A11Y").is_some() {
        return;
    }
    let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
        return;
    };
    let bus = std::path::Path::new(&runtime).join("at-spi/bus_0");
    if std::os::unix::net::UnixStream::connect(bus).is_err() {
        // SAFETY: chamado antes de qualquer init do GTK/glib.
        unsafe { std::env::set_var("GTK_A11Y", "none") };
    }
}
