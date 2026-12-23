mod budgets;
mod categories;
mod confirm_delete;
mod data;
mod form;
mod help;
mod movements;
mod summary;
mod widgets;

use crate::app::{App, DeleteTarget, View};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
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
        View::Categories => categories::render_categories(frame, app),
        View::AddCategory => categories::render_add_category(frame, app),
        View::EditCategory => categories::render_edit_category(frame, app),
        View::Budgets => budgets::render_budgets(frame, app),
        View::AddBudget => budgets::render_add_budget(frame, app),
        View::Data => data::render_data(frame, app),
        View::Summary => summary::render_summary(frame, app),
        View::Help => help::render_help(frame, app),
        View::ConfirmDelete => match app.delete_confirm {
            Some(crate::app::DeleteTarget::Category(_)) => {
                categories::render_confirm_delete_category(frame, app);
            }
            _ => confirm_delete::render_confirm_delete(frame, app),
        },
    }
}

/// Maneja una pulsación de teclado según la vista actual.
pub fn handle_input(app: &mut App, key: KeyEvent) {
    if key.kind == KeyEventKind::Release {
        return;
    }

    match app.view {
        View::Splash => {
            app.view = View::Movements;
            app.splash_start = None;
            app.status.clear();
        }
        View::Movements => movements::handle_movements_input(app, key),
        View::AddMovement | View::EditMovement => form::handle_form_input(app, key),
        View::Categories => categories::handle_categories_input(app, key),
        View::AddCategory => categories::handle_add_category_input(app, key),
        View::EditCategory => categories::handle_edit_category_input(app, key),
        View::Budgets => budgets::handle_budgets_input(app, key),
        View::AddBudget => budgets::handle_add_budget_input(app, key),
        View::Data => data::handle_data_input(app, key),
        View::Summary => match key.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('b') => {
                app.view = View::Movements;
                app.status.clear();
                app.selected = app.selected.min(app.movements.len().saturating_sub(1));
            }
            _ => {}
        },
        View::Help => match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                app.help_scroll = app.help_scroll.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                app.help_scroll = app.help_scroll.saturating_sub(1);
            }
            KeyCode::PageDown => {
                app.help_scroll = app.help_scroll.saturating_add(5);
            }
            KeyCode::PageUp => {
                app.help_scroll = app.help_scroll.saturating_sub(5);
            }
            KeyCode::Esc | KeyCode::Char('b') | KeyCode::Char('h') => {
                app.help_scroll = 0;
                app.status.clear();
                app.view = View::Movements;
                app.selected = app.selected.min(app.movements.len().saturating_sub(1));
            }
            KeyCode::Char('q') => {
                app.should_quit = true;
            }
            _ => {}
        },
        View::ConfirmDelete => match app.delete_confirm {
            Some(crate::app::DeleteTarget::Category(_)) => {
                categories::handle_confirm_delete_category_input(app, key);
            }
            _ => match key.code {
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    confirmar_eliminacion(app);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    cancelar_eliminacion(app);
                }
                _ => {}
            },
        },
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
        DeleteTarget::Category(_) => {
            // Manejado por categories::handle_confirm_delete_category_input
        }
    }

    app.view = View::Movements;
}

/// Cancela la eliminación y vuelve a la pantalla de movimientos.
fn cancelar_eliminacion(app: &mut App) {
    app.delete_confirm = None;
    app.view = View::Movements;
}