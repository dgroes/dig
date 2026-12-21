mod budgets;
mod confirm_delete;
mod form;
mod help;
mod movements;
mod summary;
mod widgets;

use crossterm::event::{KeyCode, KeyEvent};
use crate::app::{App, DeleteTarget, View};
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
        View::ConfirmDelete => confirm_delete::render_confirm_delete(frame, app),
    }
}

/// Maneja una pulsación de teclado según la vista actual.
pub fn handle_input(app: &mut App, key: KeyEvent) {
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
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('b') => {
                    if widgets::puede_accionar(app) {
                        app.view = View::Movements;
                        app.selected = app.selected.min(app.movements.len().saturating_sub(1));
                    }
                }
                _ => {}
            }
        }
        View::ConfirmDelete => {
            match key.code {
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    if widgets::puede_accionar(app) {
                        confirmar_eliminacion(app);
                    }
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    if widgets::puede_accionar(app) {
                        cancelar_eliminacion(app);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Confirma la eliminación del objeto pendiente y ejecuta el borrado real.
fn confirmar_eliminacion(app: &mut App) {
    let target = match app.delete_confirm.take() {
        Some(t) => t,
        None => {
            app.view = View::Movements;
            return;
        }
    };

    match target {
        DeleteTarget::Movement(id) => {
            use crate::tracker::delete as delete_movement;
            use crate::tracker::list_m as list_movements;
            if delete_movement(id).unwrap_or(false) {
                app.movements = list_movements().unwrap_or_default();
                app.selected = app.selected.min(app.movements.len().saturating_sub(1));
                app.list_scroll = 0;
                app.status = format!("Movimiento #{id} eliminado.");
            } else {
                app.status = "No se pudo eliminar el movimiento.".to_string();
            }
        }
        DeleteTarget::Budget(id) => {
            use crate::budget::delete as delete_budget;
            use crate::budget::list_m as list_budgets;
            if delete_budget(id).unwrap_or(false) {
                app.budgets = list_budgets().unwrap_or_default();
                app.selected = app.selected.min(app.budgets.len().saturating_sub(1));
                app.status = format!("Presupuesto #{id} eliminado.");
            } else {
                app.status = "No se pudo eliminar el presupuesto.".to_string();
            }
        }
    }

    app.view = View::Movements;
}

/// Cancela la eliminación y vuelve a la pantalla de movimientos.
fn cancelar_eliminacion(app: &mut App) {
    app.delete_confirm = None;
    app.view = View::Movements;
}
