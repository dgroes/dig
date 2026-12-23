use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, View};
use crate::ui::widgets::{COLOR_DANGER, COLOR_PRIMARY, COLOR_SUCCESS, COLOR_TEXT};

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
                Span::raw(format!("{:04}-{:02}  ", b.year, b.month)),
                Span::raw(" | "),
                Span::styled(
                    format!("${}", b.amount),
                    Style::default().fg(crate::ui::widgets::COLOR_SUCCESS),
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

/// Renderiza el formulario para añadir un presupuesto.
pub fn render_add_budget(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3), // título
        Constraint::Length(1), // mes
        Constraint::Length(1), // monto
        Constraint::Length(1), // separador
        Constraint::Length(3), // botones
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Añadir presupuesto", app);

    let campos = [
        ("Mes (YYYY-MM):", &app.form_date, "2026-12"),
        ("Monto:", &app.form_amount, "ej. 300000"),
    ];

    for (i, (etiqueta, valor, placeholder)) in campos.iter().enumerate() {
        let focused = app.form_focus == i;
        let texto_valor = *valor;
        let mostrar = if texto_valor.is_empty() {
            placeholder.to_string()
        } else {
            texto_valor.clone()
        };
        let texto = format!("{etiqueta:<20} {mostrar}");
        let estilo = if focused {
            Style::default().bg(COLOR_PRIMARY).fg(Color::Black)
        } else {
            Style::default()
        };
        let parrafo = Paragraph::new(Line::from(Span::styled(texto, estilo)))
            .wrap(Wrap { trim: true });
        frame.render_widget(parrafo, areas[i + 1]);

        if focused {
            let x = areas[i + 1].left() + 20 + 1 + app.input_cursor as u16;
            frame.set_cursor_position((x, areas[i + 1].top()));
        }
    }

    // Botones.
    let btn_guardar = if app.form_focus == 2 { "▶ GUARDAR" } else { "  GUARDAR  " };
    let btn_cancelar = if app.form_focus == 3 { "▶ CANCELAR" } else { "  CANCELAR  " };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default()
                .fg(if app.form_focus == 2 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 2 { COLOR_SUCCESS } else { Color::Black }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default()
                .fg(if app.form_focus == 3 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 3 { COLOR_DANGER } else { Color::Black }),
        ),
    ]);
    frame.render_widget(botones, areas[4]);
}

/// Maneja la entrada de teclado en el formulario de añadir presupuesto.
pub fn handle_add_budget_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            cancelar_alta_presupuesto(app);
        }
        KeyCode::Tab | KeyCode::Enter => {
            if app.form_focus == 2 {
                guardar_presupuesto(app);
                return;
            }
            if app.form_focus == 3 {
                cancelar_alta_presupuesto(app);
                return;
            }
            let siguiente = (app.form_focus + 1) % 4; // 2 campos + 2 botones
            app.form_focus = siguiente;
            colocar_cursor_presupuesto(app);
        }
        KeyCode::Char(' ') if app.form_focus == 2 => {
            guardar_presupuesto(app);
        }
        KeyCode::Char(' ') if app.form_focus == 3 => {
            cancelar_alta_presupuesto(app);
        }
        KeyCode::Char(c)
            if (key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT)
                && app.form_focus < 2 =>
        {
            let cursor = app.input_cursor;
            campo_presupuesto_mut(app).insert(cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::Backspace => {
            if app.form_focus >= 2 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_presupuesto(app);
            let new_cursor = prev_char_boundary(campo, cursor);
            campo_presupuesto_mut(app).remove(new_cursor);
            app.input_cursor = new_cursor;
        }
        KeyCode::Delete => {
            if app.form_focus >= 2 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_presupuesto(app);
            if cursor < campo.len() {
                let new_cursor = next_char_boundary(campo, cursor);
                campo_presupuesto_mut(app).remove(cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Left => {
            if app.form_focus >= 2 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_presupuesto(app);
            app.input_cursor = prev_char_boundary(campo, cursor);
        }
        KeyCode::Right => {
            if app.form_focus >= 2 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_presupuesto(app);
            if cursor < campo.len() {
                app.input_cursor = next_char_boundary(campo, cursor);
            }
        }
        KeyCode::Home => {
            if app.form_focus < 2 {
                app.input_cursor = 0;
            }
        }
        KeyCode::End => {
            if app.form_focus < 2 {
                app.input_cursor = campo_presupuesto(app).len();
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                app.form_focus = (app.form_focus + 1) % 4;
                colocar_cursor_presupuesto(app);
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                app.form_focus = (app.form_focus + 3) % 4;
                colocar_cursor_presupuesto(app);
            }
        }
        KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => {
            guardar_presupuesto(app);
        }
        _ => {}
    }
}

/// Coloca el cursor al final del campo activo (o en 0 si el foco es un botón).
fn colocar_cursor_presupuesto(app: &mut App) {
    let cursor = if app.form_focus < 2 {
        campo_presupuesto(app).len()
    } else {
        0
    };
    app.input_cursor = cursor;
}

/// Devuelve el campo de texto activo del formulario de presupuesto.
fn campo_presupuesto(app: &App) -> &String {
    if app.form_focus == 0 {
        &app.form_date
    } else {
        &app.form_amount
    }
}

/// Devuelve el campo de texto activo del formulario de presupuesto (mutable).
fn campo_presupuesto_mut(app: &mut App) -> &mut String {
    if app.form_focus == 0 {
        &mut app.form_date
    } else {
        &mut app.form_amount
    }
}

/// Retrocede al límite de carácter anterior desde un offset en bytes.
fn prev_char_boundary(s: &str, byte_idx: usize) -> usize {
    s[..byte_idx]
        .char_indices()
        .last()
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// Avanza al límite de carácter siguiente desde un offset en bytes.
fn next_char_boundary(s: &str, byte_idx: usize) -> usize {
    s[byte_idx..]
        .char_indices()
        .next()
        .map(|(i, _)| byte_idx + i)
        .unwrap_or(s.len())
}

/// Cierra el formulario de alta de presupuesto sin guardar.
fn cancelar_alta_presupuesto(app: &mut App) {
    app.form_date.clear();
    app.form_amount.clear();
    app.input_cursor = 0;
    app.form_focus = 0;
    app.view = View::Budgets;
}

/// Valida y guarda el presupuesto del formulario.
fn guardar_presupuesto(app: &mut App) {
    use chrono::Datelike;

    let fecha_txt = app.form_date.trim().to_string();
    // NaiveDate requiere día; añadimos "-01" para reutilizar su validación.
    let fecha = match chrono::NaiveDate::parse_from_str(&format!("{fecha_txt}-01"), "%Y-%m-%d") {
        Ok(f) => f,
        Err(_) => {
            app.status = "Mes inválido. Use formato YYYY-MM.".to_string();
            return;
        }
    };

    let monto: i64 = match app.form_amount.trim().parse() {
        Ok(v) if v > 0 => v,
        _ => {
            app.status = "Monto inválido. Use un número entero mayor que 0.".to_string();
            return;
        }
    };

    use crate::budget::add as add_budget;
    add_budget(fecha.year() as u32, fecha.month(), monto);

    use crate::budget::list_m as list_budgets;
    app.budgets = list_budgets().unwrap_or_default();
    app.selected = app.selected.min(app.budgets.len().saturating_sub(1));
    app.form_date.clear();
    app.form_amount.clear();
    app.input_cursor = 0;
    app.form_focus = 0;
    app.view = View::Budgets;
    app.status = "Presupuesto añadido.".to_string();
}

/// Maneja la entrada de teclado en la lista de presupuestos.
pub fn handle_budgets_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('b') => {
            app.view = crate::app::View::Movements;
            app.selected = app.selected.min(app.movements.len().saturating_sub(1));
        }
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('a') => {
            // Abrir el formulario de alta de presupuesto con el mes actual.
            app.view = View::AddBudget;
            app.form_date = chrono::Local::now().format("%Y-%m").to_string();
            app.form_amount.clear();
            app.input_cursor = app.form_date.len();
            app.form_focus = 0;
        }
        KeyCode::Char('d') => {
            if let Some(b) = app.budgets.get(app.selected).cloned() {
                app.delete_confirm = Some(crate::app::DeleteTarget::Budget(b.id));
                app.view = crate::app::View::ConfirmDelete;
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
