mod budgets;
mod form;
mod help;
mod movements;
mod summary;
mod widgets;

use crate::app::{App, View};
use ratatui::Frame;

/// Punto de entrada del renderizado. Despacha a la vista actual.
pub fn render(frame: &mut Frame, app: &mut App) {
    // Auto-avance del splash tras 1 segundo.
    if app.view == View::Splash {
        if let Some(start) = app.splash_start {
            if start.elapsed().as_secs() >= 1 {
                app.view = View::Movements;
                app.splash_start = None;
            }
        }
    }

    match app.view {
        View::Splash => widgets::render_splash(frame),
        View::Movements => movements::render_movements(frame, app),
        View::AddMovement => form::render_form(frame, app, "Añadir movimiento", None),
        View::EditMovement => form::render_form(frame, app, "Editar movimiento", app.editing_id),
        View::Budgets => budgets::render_budgets(frame, app),
        View::Summary => summary::render_summary(frame, app),
        View::Help => help::render_help(frame, app),
    }
}

/// Maneja una pulsación de teclado según la vista actual.
pub fn handle_input(app: &mut App, key: crossterm::event::KeyEvent) {
    match app.view {
        View::Splash => {
            app.view = View::Movements;
            app.splash_start = None;
        }
        View::Movements => movements::handle_movements_input(app, key),
        View::AddMovement | View::EditMovement => form::handle_form_input(app, key),
        View::Budgets => budgets::handle_budgets_input(app, key),
        View::Summary | View::Help => {
            match key.code {
                crossterm::event::KeyCode::Esc
                | crossterm::event::KeyCode::Char('q')
                | crossterm::event::KeyCode::Char('b') => {
                    if widgets::puede_accionar(app) {
                        app.view = View::Movements;
                        app.selected = app.selected.min(app.movements.len().saturating_sub(1));
                    }
                }
                _ => {}
            }
        }
    }
}
