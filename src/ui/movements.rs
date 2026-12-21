use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::{App, View};
use crate::tracker::Movement;
use crate::ui::widgets::{
    COLOR_DANGER, COLOR_DIM, COLOR_PRIMARY, COLOR_SUCCESS, COLOR_TEXT,
};

/// Abre el formulario de edición para el movimiento seleccionado.
pub fn editar_seleccionado(app: &mut App) {
    if let Some(m) = app.selected_movement().cloned() {
        app.view = View::EditMovement;
        crate::ui::form::rellenar_formulario(app, &m);
    }
}

/// Abre el formulario de alta de movimiento.
pub fn abrir_alta(app: &mut App) {
    app.view = View::AddMovement;
    crate::ui::form::limpiar_formulario(app);
}

/// Elimina el movimiento seleccionado.
pub fn eliminar_seleccionado(app: &mut App) {
    // Clonar el id para no mantener el préstamo de movements al reasignar.
    let id = match app.selected_movement() {
        Some(m) => m.id,
        None => return,
    };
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

/// Ajusta el desplazamiento para que la selección quede visible.
pub fn ajustar_desplazamiento(app: &mut App) {
    let movimientos = &app.movements;
    if movimientos.is_empty() {
        app.list_scroll = 0;
        return;
    }
    let visible = 10usize; // aproximación de filas visibles
    let sel = app.selected;
    if sel < app.list_scroll as usize {
        app.list_scroll = sel as u16;
    } else if sel >= app.list_scroll as usize + visible {
        app.list_scroll = (sel + 1 - visible) as u16;
    }
}

/// Renderiza la lista de movimientos con desplazamiento.
pub fn render_movements(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3), // cabecera
        Constraint::Min(0),    // lista
        Constraint::Length(3), // barra de ayuda
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Movimientos", app);

    let movimientos = &app.movements;
    let total: i64 = movimientos.iter().map(|m| m.amount).sum();

    // Estadísticas rápidas en la cabecera (al pie del título).
    let stats = Line::from(vec![
        Span::styled("Total: ", Style::default().fg(COLOR_DIM)),
        Span::styled(
            format!("${total}  "),
            Style::default().fg(if total >= 0 { COLOR_SUCCESS } else { COLOR_DANGER }),
        ),
        Span::styled("Movimientos: ", Style::default().fg(COLOR_DIM)),
        Span::styled(
            format!("{}", movimientos.len()),
            Style::default().fg(COLOR_TEXT),
        ),
    ]);
    frame.render_widget(stats, Rect {
        x: areas[0].left() + 2,
        y: areas[0].top() + 1,
        width: areas[0].width.saturating_sub(4),
        height: 1,
    });

    // Lista con desplazamiento.
    let visible = areas[1].height.saturating_sub(2) as usize;
    let scroll = app.list_scroll as usize;

    let mut state = ListState::default();
    let seleccionado = app.selected;
    state.select(if seleccionado < movimientos.len() {
        Some(seleccionado.saturating_sub(scroll))
    } else {
        None
    });

    let items: Vec<ListItem> = movimientos
        .iter()
        .enumerate()
        .skip(scroll)
        .take(visible)
        .map(|(i, m)| movement_line(m, i == seleccionado))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(format!(" Movimiento #{} ", seleccionado + 1))
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">>");

    frame.render_stateful_widget(list, areas[1], &mut state);

    crate::ui::widgets::render_footer(
        frame,
        areas[2],
        "↑↓ navegar  ·  a añadir  ·  e editar  ·  d eliminar  ·  b presupuestos  ·  s resumen  ·  h ayuda  ·  q salir",
    );
}

/// Construye una fila de movimiento para la lista.
fn movement_line(m: &Movement, selected: bool) -> ListItem<'_> {
    let sign = if m.amount >= 0 { "+" } else { "" };
    let amount_style = if m.amount >= 0 {
        Style::default().fg(COLOR_SUCCESS)
    } else {
        Style::default().fg(COLOR_DANGER)
    };
    let content = vec![
        Span::raw(format!("{}  ", if selected { ">" } else { " " })),
        Span::styled(format!("#{} ", m.id), Style::default().fg(COLOR_PRIMARY)),
        Span::raw(m.date.clone()),
        Span::raw(" | "),
        Span::raw(m.description.clone()),
        Span::raw(" | "),
        Span::raw(m.category.clone()),
        Span::raw(" | "),
        Span::styled(format!("{}${}", sign, m.amount), amount_style),
    ];
    ListItem::new(Line::from(content)).style(if selected {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    })
}

/// Maneja la entrada de teclado en la lista de movimientos.
pub fn handle_movements_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.should_quit = true;
            }
        }
        KeyCode::Char('h') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.view = View::Help;
            }
        }
        KeyCode::Char('s') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.view = View::Summary;
            }
        }
        KeyCode::Char('b') => {
            if crate::ui::widgets::puede_accionar(app) {
                app.view = View::Budgets;
                app.selected = app.selected.min(app.budgets.len().saturating_sub(1));
            }
        }
        KeyCode::Char('a') => {
            if crate::ui::widgets::puede_accionar(app) {
                abrir_alta(app);
            }
        }
        KeyCode::Char('e') => {
            if crate::ui::widgets::puede_accionar(app) {
                editar_seleccionado(app);
            }
        }
        KeyCode::Char('d') => {
            if crate::ui::widgets::puede_accionar(app) {
                eliminar_seleccionado(app);
            }
        }
        KeyCode::Char('D') => {
            // reindexar IDs (utilidad del programador)
            if crate::ui::widgets::puede_accionar(app) {
                use crate::tracker::reindex;
                let _ = reindex();
                use crate::tracker::list_m as list_movements;
                app.movements = list_movements().unwrap_or_default();
                app.status = "IDs reindexados.".to_string();
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                app.selected = app.selected.saturating_sub(1);
                ajustar_desplazamiento(app);
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                if app.selected + 1 < app.movements.len() {
                    app.selected += 1;
                }
                ajustar_desplazamiento(app);
            }
        }
        KeyCode::Home => {
            app.selected = 0;
            app.list_scroll = 0;
        }
        KeyCode::End => {
            app.selected = app.movements.len().saturating_sub(1);
            ajustar_desplazamiento(app);
        }
        _ => {}
    }
}
