use ratatui::{
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::App;
use crate::ui::widgets::{COLOR_PRIMARY, COLOR_SUCCESS};

/// Renderiza la lista de presupuestos.
pub fn render_budgets(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),   // cabecera
        Constraint::Min(0),      // lista
        Constraint::Length(3),   // barra de ayuda
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Presupuestos", app);

    let presupuestos = &app.budgets;
    let mut state = ListState::default();
    state.select(if app.selected < presupuestos.len() {
        Some(app.selected)
    } else {
        None
    });

    let items: Vec<ListItem> = presupuestos
        .iter()
        .map(|b| {
            ListItem::new(Line::from(vec![
                Span::styled(format!("#{}  ", b.id), Style::default().fg(COLOR_PRIMARY)),
                Span::raw(format!("{:04}-{:02}-{:02}  ", b.year, b.month, b.day)),
                Span::raw(" | "),
                Span::styled(
                    format!("${}", b.amount),
                    Style::default().fg(COLOR_SUCCESS),
                ),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Presupuestos ")
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">>");

    frame.render_stateful_widget(list, areas[1], &mut state);

    crate::ui::widgets::render_footer(
        frame,
        areas[2],
        "↑↓ navegar  ·  a añadir presupuesto  ·  d eliminar  ·  b volver a movimientos",
    );
}

/// Maneja la entrada de teclado en la lista de presupuestos.
pub fn handle_budgets_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('b') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.view = crate::app::View::Movements;
                app.selected = app.selected.min(app.movements.len().saturating_sub(1));
            }
        }
        KeyCode::Char('q') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.should_quit = true;
            }
        }
        KeyCode::Char('a') => {
            if crate::ui::widgets::puede_accionar(app) {
                // Añadir presupuesto para hoy con monto del campo Monto.
                use chrono::Datelike;
                let hoy = chrono::Local::now();
                let monto: i64 = app.form_amount.trim().parse().unwrap_or(0);
                if monto > 0 {
                    use crate::budget::add as add_budget;
                    add_budget(hoy.year() as u32, hoy.month() as u32, hoy.day() as u32, monto);
                    use crate::budget::list_m as list_budgets;
                    app.budgets = list_budgets().unwrap_or_default();
                    app.form_amount.clear();
                    app.status = "Presupuesto añadido.".to_string();
                } else {
                    app.status = "Ingrese un monto válido en el campo Monto.".to_string();
                }
            }
        }
        KeyCode::Char('d') => {
            if crate::ui::widgets::puede_accionar(app) {
                if let Some(b) = app.budgets.get(app.selected).cloned() {
                    use crate::budget::delete as delete_budget;
                    if delete_budget(b.id).unwrap_or(false) {
                        use crate::budget::list_m as list_budgets;
                        app.budgets = list_budgets().unwrap_or_default();
                        app.selected = app.selected.min(app.budgets.len().saturating_sub(1));
                        app.status = "Presupuesto eliminado.".to_string();
                    }
                }
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                app.selected = app.selected.saturating_sub(1);
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                if app.selected + 1 < app.budgets.len() {
                    app.selected += 1;
                }
            }
        }
        _ => {}
    }
}
