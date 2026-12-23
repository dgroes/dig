mod app;
mod budget;
mod category;
mod config;
mod storage;
mod tracker;
mod ui;
mod utils;

use crossterm::event::{self, Event, KeyEventKind};
use crate::app::View;
use ui::{handle_input, render};

fn main() -> std::io::Result<()> {
    // Cargar configuración de datos (data/config.json) antes de leer nada.
    config::init();

    let mut app = app::App::new(Vec::new(), Vec::new(), Vec::new());
    if let Err(e) = app.reload_data() {
        app.status = format!("Error al cargar los datos: {e}");
    }

    // Inicializar la terminal en modo TUI
    let mut terminal = ratatui::init();

    let result = run_loop(&mut terminal, &mut app);

    // Restaurar siempre, tanto en Ok como en Err
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, app: &mut app::App) -> std::io::Result<()> {
    // bucle de la interfaz
    loop {
        terminal.draw(|frame| render(frame, app))?;

        if app.should_quit {
            break Ok(());
        }

        // Espera hasta 100 ms por una tecla; si no hay, vuelve a girar
        // para que el splash avance solo al cumplir 1 segundo.
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // Ignorar solo eventos de soltar: permitir Press y Repeat
                // para que mantener pulsada una tecla (borrar, flechas) repita.
                if key.kind == KeyEventKind::Release {
                    continue;
                }

                // En vistas de texto (formulario) dejamos escribir libremente.
                // En otras vistas aplicamos cooldown para evitar repetición del teclado.
                let is_text_view = matches!(
                    app.view,
                    View::AddMovement
                        | View::EditMovement
                        | View::AddCategory
                        | View::EditCategory
                        | View::AddBudget
                        | View::Data
                );
                if !is_text_view && !app.accept_key(key.code) {
                    continue;
                }

                handle_input(app, key);
            }
        }
    }
}
