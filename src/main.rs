mod app;
mod budget;
mod storage;
mod tracker;
mod ui;
mod utils;
mod category;

use crossterm::event::{self, Event, KeyEventKind};
use crate::app::View;
use tracker::list_m;
use ui::{handle_input, render};

fn main() -> std::io::Result<()> {
    let movimientos = list_m().unwrap_or_default();
    let presupuestos = budget::list_m().unwrap_or_default();
    let mut categorias = category::list_m().unwrap_or_default();

    // Asegurar que exista la categoría por defecto "Sin categoría".
    if !categorias.iter().any(|c| c.name == "Sin categoría") {
        use crate::category::add as add_category;
        add_category("Sin categoría".to_string());
        categorias = category::list_m().unwrap_or_default();
    }

    let mut app = app::App::new(movimientos, presupuestos, categorias);

    // Migración: asegurar que todo movimiento tenga un category_id válido.
    // Movimientos antiguos (sin category_id) tienen 0; asignarles "Sin categoría".
    if let Some(default_cat) = app
        .categories
        .iter()
        .find(|c| c.name == "Sin categoría")
    {
        let default_id = default_cat.id;
        let mut migrated = false;
        for m in &mut app.movements {
            if m.category_id == 0 {
                m.category_id = default_id;
                migrated = true;
            }
        }
        if migrated {
            use crate::storage::save_document;
            save_document("data/movements.json", &app.movements);
        }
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
                // Ignorar eventos que no sean de presionar (evita doble evento Press+Release)
                if key.kind != KeyEventKind::Press {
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
                );
                if !is_text_view && !app.accept_key(key.code) {
                    continue;
                }

                handle_input(app, key);
            }
        }
    }
}
