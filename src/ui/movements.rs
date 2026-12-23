use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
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
    // Establecer "Sin categoría" por defecto.
    if let Some(default) = app
        .categories
        .iter()
        .find(|c| c.name == "Sin categoría")
    {
        app.form_category_id = default.id;
        app.form_category = default.name.clone();
        app.form_category_index = app
            .categories
            .iter()
            .position(|c| c.id == default.id)
            .unwrap_or(0);
    }
}

/// Elimina el movimiento seleccionado.
/// No borra directamente: establece la confirmación para mostrar el diálogo emergente.
pub fn eliminar_seleccionado(app: &mut App) {
    // Clonar el id para no mantener el préstamo de movements al reasignar.
    let id = match app.selected_movement() {
        Some(m) => m.id,
        None => return,
    };
    app.delete_confirm = Some(crate::app::DeleteTarget::Movement(id));
    app.view = crate::app::View::ConfirmDelete;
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

/// Un ítem estilizado del encabezado con su ancho visible.
struct HeaderItem {
    spans: Vec<Span<'static>>,
    width: usize,
}

/// Crea un ítem "Etiqueta: valor" para el encabezado.
fn header_item(label: &str, value: String, color: Color) -> HeaderItem {
    let spans = vec![
        Span::styled(format!("{label}: "), Style::default().fg(COLOR_DIM)),
        Span::styled(value.clone(), Style::default().fg(color)),
    ];
    HeaderItem {
        width: label.chars().count() + 2 + value.chars().count(),
        spans,
    }
}

/// Empaqueta los ítems en filas según el ancho disponible (grid responsivo).
fn pack_header_items(items: Vec<HeaderItem>, max_width: usize) -> Vec<Line<'static>> {
    const SEP: &str = "  ·  ";
    let sep_width = SEP.chars().count();
    let max_width = max_width.max(1);

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current: Vec<Span<'static>> = Vec::new();
    let mut current_width = 0usize;

    for item in items {
        let needed = if current.is_empty() {
            item.width
        } else {
            sep_width + item.width
        };
        if !current.is_empty() && current_width + needed > max_width {
            lines.push(Line::from(current));
            current = Vec::new();
            current_width = 0;
        }
        if !current.is_empty() {
            current.push(Span::raw(SEP));
            current_width += sep_width;
        }
        current.extend(item.spans);
        current_width += item.width;
    }

    if !current.is_empty() {
        lines.push(Line::from(current));
    }
    if lines.is_empty() {
        lines.push(Line::from(""));
    }
    lines
}

/// Renderiza la lista de movimientos con desplazamiento.
pub fn render_movements(frame: &mut ratatui::Frame, app: &App) {
    use chrono::Datelike;

    let movimientos = &app.movements;
    let total: i64 = movimientos.iter().map(|m| m.amount).sum();

    // Presupuesto y gasto del mes en curso.
    let hoy = chrono::Local::now();
    let (anio_actual, mes_actual) = (hoy.year(), hoy.month());

    let presupuesto_mes: i64 = app
        .budgets
        .iter()
        .filter(|b| b.year == anio_actual as u32 && b.month == mes_actual)
        .map(|b| b.amount)
        .sum();

    // Gastos del mes: solo movimientos negativos cuya fecha caiga en el mes actual.
    let gasto_mes: i64 = movimientos
        .iter()
        .filter(|m| m.amount < 0)
        .filter(|m| {
            chrono::NaiveDate::parse_from_str(&m.date, "%Y-%m-%d")
                .map(|f| f.year() == anio_actual && f.month() == mes_actual)
                .unwrap_or(false)
        })
        .map(|m| m.amount.saturating_abs())
        .sum();

    let superado = presupuesto_mes > 0 && gasto_mes > presupuesto_mes;
    let color_gasto = if superado { COLOR_DANGER } else { COLOR_TEXT };

    let valor_presupuesto = if presupuesto_mes > 0 {
        format!("${presupuesto_mes}")
    } else {
        "—".to_string()
    };
    let color_presupuesto = if presupuesto_mes > 0 { COLOR_TEXT } else { COLOR_DIM };

    let valor_gasto = if presupuesto_mes > 0 {
        let porcentaje = (gasto_mes as f64 / presupuesto_mes as f64 * 100.0).round() as i64;
        format!("${gasto_mes} ({porcentaje}%)")
    } else {
        format!("${gasto_mes}")
    };

    // Construir ítems y empaquetarlos según el ancho de la terminal.
    let items = vec![
        header_item(
            "Total",
            format!("${total}"),
            if total >= 0 { COLOR_SUCCESS } else { COLOR_DANGER },
        ),
        header_item("Movimientos", format!("{}", movimientos.len()), COLOR_TEXT),
        header_item("Presupuesto", valor_presupuesto, color_presupuesto),
        header_item("Gastado", valor_gasto, color_gasto),
    ];

    let max_item_width = frame.area().width.saturating_sub(4) as usize;
    let item_lines = pack_header_items(items, max_item_width);

    // Cabecera: 2 bordes + 1 fila título/estado + filas de ítems.
    let max_header_height = frame.area().height.saturating_sub(6).max(4);
    let header_height = (3 + item_lines.len() as u16).min(max_header_height);

    let areas = Layout::vertical([
        Constraint::Length(header_height), // cabecera (título/estado + estadísticas)
        Constraint::Min(0),                // lista
        Constraint::Length(4),             // barra de ayuda (permite 2 líneas con bordes)
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Movimientos", app);

    // Estadísticas en las filas interiores bajo el título/estado.
    let stats_height = areas[0].height.saturating_sub(3);
    if stats_height > 0 {
        let stats_area = Rect {
            x: areas[0].left() + 1,
            y: areas[0].top() + 2,
            width: areas[0].width.saturating_sub(2),
            height: stats_height,
        };
        frame.render_widget(Paragraph::new(item_lines), stats_area);
    }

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
        .map(|(i, m)| {
            let category_name = app.category_name_by_id(m.category_id);
            movement_line(m, category_name, i == seleccionado)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(format!(" Movimientos"))
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">>");

    frame.render_stateful_widget(list, areas[1], &mut state);

    crate::ui::widgets::render_footer(
        frame,
        areas[2],
        "↑↓ mover · f datos · a añadir · e editar · d borrar · b presup. · c cats · s resumen · h ayuda · q salir",
    );
}

/// Construye una fila de movimiento para la lista.
 // o usa chars().count() si no quieres dependencia extra

fn truncate_ellipsis(text: &str, max_chars: usize) -> String {
    let total = text.chars().count();
    if total <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn pad_col(text: &str, width: usize) -> String {
    let truncated = truncate_ellipsis(text, width);
    let len = truncated.chars().count();
    if len < width {
        format!("{}{}", truncated, " ".repeat(width - len))
    } else {
        truncated
    }
}

fn movement_line<'a>(m: &'a Movement, category_name: String, selected: bool) -> ListItem<'a> {
    let sign = if m.amount >= 0 { "+" } else { "" };
    let amount_str = format!("{}${}", sign, m.amount);
    let amount_style = if m.amount >= 0 {
        Style::default().fg(COLOR_SUCCESS)
    } else {
        Style::default().fg(COLOR_DANGER)
    };

    let id_col = format!("#{:<3}", m.id);
    let date_col = pad_col(&m.date, 10);
    let desc_col = pad_col(&m.description, 18);
    let cat_col = pad_col(&category_name, 12);
    let amount_col = format!("{:>8}", amount_str);

    let row_style = if selected {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    };

    let content = vec![
        Span::raw(if selected { ">> " } else { "   " }),
        Span::styled(id_col, Style::default().fg(COLOR_PRIMARY)),
        Span::raw(" "),
        Span::raw(date_col),
        Span::raw(" │ "),
        Span::raw(desc_col),
        Span::raw(" │ "),
        Span::raw(cat_col),
        Span::raw(" │ "),
        Span::styled(amount_col, amount_style),
    ];

    ListItem::new(Line::from(content)).style(row_style)
}

/// Maneja la entrada de teclado en la lista de movimientos.
pub fn handle_movements_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('h') => {
            app.view = View::Help;
        }
        KeyCode::Char('s') => {
            app.view = View::Summary;
        }
        KeyCode::Char('b') => {
            app.view = View::Budgets;
            app.selected = app.selected.min(app.budgets.len().saturating_sub(1));
        }
        KeyCode::Char('c') => {
            app.view = View::Categories;
            app.selected_category = app.selected_category.min(app.categories.len().saturating_sub(1));
        }
        KeyCode::Char('a') => {
            abrir_alta(app);
        }
        KeyCode::Char('e') => {
            editar_seleccionado(app);
        }
        KeyCode::Char('d') => {
            eliminar_seleccionado(app);
        }
        KeyCode::Char('D') | KeyCode::Char('f') => {
            crate::ui::data::abrir_datos(app);
        }
        KeyCode::Char('R') => {
            // reindexar IDs (utilidad del programador)
            use crate::tracker::reindex;
            let _ = reindex();
            use crate::tracker::list_m as list_movements;
            app.movements = list_movements().unwrap_or_default();
            app.status = "IDs reindexados.".to_string();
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
