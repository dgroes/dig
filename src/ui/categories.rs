use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::{App, DeleteTarget, View};
use crate::category::DeleteResult;
use crate::ui::widgets::{COLOR_DANGER, COLOR_DIM, COLOR_PRIMARY, COLOR_SUCCESS, COLOR_TEXT};

/// Renderiza la lista de categorías.
pub fn render_categories(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),   // cabecera
        Constraint::Min(0),      // lista
        Constraint::Length(3),   // barra de ayuda
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Categorías", app);

    let categorias = &app.categories;
    let mut state = ListState::default();
    state.select(if app.selected_category < categorias.len() {
        Some(app.selected_category)
    } else {
        None
    });

    let items: Vec<ListItem> = categorias
        .iter()
        .map(|c| {
            let es_default = c.name == "Sin categoría";
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("#{}  ", c.id),
                    Style::default().fg(COLOR_PRIMARY),
                ),
                Span::raw(&c.name),
                if es_default {
                    Span::styled(
                        "  (por defecto)",
                        Style::default().fg(COLOR_DIM),
                    )
                } else {
                    Span::raw("")
                },
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Categorías ")
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">>");

    frame.render_stateful_widget(list, areas[1], &mut state);

    crate::ui::widgets::render_footer(
        frame,
        areas[2],
        "↑↓ navegar  ·  a añadir  ·  e editar  ·  d eliminar  ·  b volver a movimientos",
    );
}

/// Renderiza el formulario para añadir una categoría.
pub fn render_add_category(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),   // título
        Constraint::Length(1),   // nombre
        Constraint::Length(1),   // separador
        Constraint::Length(3),   // botones
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Añadir categoría", app);

    let nombre_label = "Nombre:";
    let mostrar = if app.form_category_name.is_empty() {
        "ej. Transporte".to_string()
    } else {
        app.form_category_name.clone()
    };
    let texto = format!("{nombre_label:<20} {mostrar}");
    let estilo = if app.form_focus == 0 {
        Style::default().bg(COLOR_PRIMARY).fg(Color::Black)
    } else {
        Style::default()
    };
    let parrafo = Paragraph::new(Line::from(Span::styled(texto, estilo)))
        .wrap(Wrap { trim: true });
    frame.render_widget(parrafo, areas[1]);

    if app.form_focus == 0 {
        let x = areas[1].left() + 20 + 1 + app.input_cursor as u16;
        frame.set_cursor_position((x, areas[1].top()));
    }

    // Botones.
    let btn_guardar = if app.form_focus == 1 { "▶ GUARDAR" } else { "  GUARDAR  " };
    let btn_cancelar = if app.form_focus == 2 { "▶ CANCELAR" } else { "  CANCELAR  " };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default()
                .fg(if app.form_focus == 1 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 1 { COLOR_SUCCESS } else { Color::Black }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default()
                .fg(if app.form_focus == 2 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 2 { COLOR_DANGER } else { Color::Black }),
        ),
    ]);
    frame.render_widget(botones, areas[3]);
}

/// Renderiza el formulario para editar una categoría.
pub fn render_edit_category(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),   // título
        Constraint::Length(1),   // nombre
        Constraint::Length(1),   // separador
        Constraint::Length(3),   // botones
    ])
    .split(frame.area());

    let titulo = if let Some(id) = app.editing_category_id {
        format!("Editar categoría #{}", id)
    } else {
        "Editar categoría".to_string()
    };
    crate::ui::widgets::render_header(frame, areas[0], &titulo, app);

    let nombre_label = "Nombre:";
    let texto = format!("{nombre_label:<20} {}", app.form_category_name);
    let estilo = if app.form_focus == 0 {
        Style::default().bg(COLOR_PRIMARY).fg(Color::Black)
    } else {
        Style::default()
    };
    let parrafo = Paragraph::new(Line::from(Span::styled(texto, estilo)))
        .wrap(Wrap { trim: true });
    frame.render_widget(parrafo, areas[1]);

    if app.form_focus == 0 {
        let x = areas[1].left() + 20 + 1 + app.input_cursor as u16;
        frame.set_cursor_position((x, areas[1].top()));
    }

    // Botones.
    let btn_guardar = if app.form_focus == 1 { "▶ GUARDAR" } else { "  GUARDAR  " };
    let btn_cancelar = if app.form_focus == 2 { "▶ CANCELAR" } else { "  CANCELAR  " };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default()
                .fg(if app.form_focus == 1 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 1 { COLOR_SUCCESS } else { Color::Black }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default()
                .fg(if app.form_focus == 2 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 2 { COLOR_DANGER } else { Color::Black }),
        ),
    ]);
    frame.render_widget(botones, areas[3]);
}

/// Maneja la entrada de teclado en la lista de categorías.
pub fn handle_categories_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('b') => {
            app.view = View::Movements;
            app.selected = app.selected.min(app.movements.len().saturating_sub(1));
        }
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('a') => {
            app.view = View::AddCategory;
            app.form_category_name.clear();
            app.input_cursor = 0;
            app.form_focus = 0;
        }
        KeyCode::Char('e') => {
            if let Some(cat) = app.selected_category().cloned() {
                if cat.name == "Sin categoría" {
                    app.status = "No se puede editar la categoría por defecto.".to_string();
                    return;
                }
                app.view = View::EditCategory;
                app.form_category_name = cat.name.clone();
                app.input_cursor = cat.name.len();
                app.form_focus = 0;
                app.editing_category_id = Some(cat.id);
            }
        }
        KeyCode::Char('d') => {
            if let Some(cat) = app.selected_category().cloned() {
                if cat.name == "Sin categoría" {
                    app.status = "No se puede eliminar la categoría por defecto.".to_string();
                    return;
                }
                app.delete_confirm = Some(DeleteTarget::Category(cat.id));
                app.view = View::ConfirmDelete;
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                app.selected_category = app.selected_category.saturating_sub(1);
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                if app.selected_category + 1 < app.categories.len() {
                    app.selected_category += 1;
                }
            }
        }
        _ => {}
    }
}

/// Coloca el cursor al final del nombre si el foco está en el campo de texto.
fn colocar_cursor_categoria(app: &mut App) {
    let cursor = if app.form_focus == 0 {
        app.form_category_name.len()
    } else {
        0
    };
    app.input_cursor = cursor;
}

/// Maneja la entrada de teclado en el formulario de añadir categoría.
pub fn handle_add_category_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.form_category_name.clear();
            app.input_cursor = 0;
            app.form_focus = 0;
            app.view = View::Categories;
        }
        KeyCode::Tab | KeyCode::Enter => {
            if app.form_focus == 1 {
                // Botón GUARDAR
                guardar_categoria(app, false);
                return;
            }
            if app.form_focus == 2 {
                // Botón CANCELAR
                app.form_category_name.clear();
                app.input_cursor = 0;
                app.form_focus = 0;
                app.view = View::Categories;
                return;
            }
            // Avanzar al siguiente campo/botón.
            let siguiente = (app.form_focus + 1) % 3;
            app.form_focus = siguiente;
            colocar_cursor_categoria(app);
        }
        KeyCode::Char(' ') if app.form_focus == 1 => {
            guardar_categoria(app, false);
            return;
        }
        KeyCode::Char(' ') if app.form_focus == 2 => {
            app.form_category_name.clear();
            app.input_cursor = 0;
            app.form_focus = 0;
            app.view = View::Categories;
            return;
        }
        KeyCode::Char(c)
            if (key.modifiers.is_empty()
                || key.modifiers == crossterm::event::KeyModifiers::SHIFT)
                && app.form_focus == 0 =>
        {
            let cursor = app.input_cursor;
            app.form_category_name.insert(cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::Backspace => {
            if app.form_focus != 0 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let new_cursor = prev_char_boundary(&app.form_category_name, cursor);
            app.form_category_name.remove(new_cursor);
            app.input_cursor = new_cursor;
        }
        KeyCode::Delete => {
            if app.form_focus != 0 {
                return;
            }
            let cursor = app.input_cursor;
            if cursor < app.form_category_name.len() {
                let new_cursor = next_char_boundary(&app.form_category_name, cursor);
                app.form_category_name.remove(cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Left => {
            if app.form_focus != 0 {
                return;
            }
            if app.input_cursor > 0 {
                let cursor = app.input_cursor;
                let new_cursor = prev_char_boundary(&app.form_category_name, cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Right => {
            if app.form_focus != 0 {
                return;
            }
            let cursor = app.input_cursor;
            if cursor < app.form_category_name.len() {
                let new_cursor = next_char_boundary(&app.form_category_name, cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Home => {
            if app.form_focus == 0 {
                app.input_cursor = 0;
            }
        }
        KeyCode::End => {
            if app.form_focus == 0 {
                app.input_cursor = app.form_category_name.len();
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                let siguiente = (app.form_focus + 1) % 3; // campo + 2 botones
                app.form_focus = siguiente;
                colocar_cursor_categoria(app);
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                let anterior = (app.form_focus + 3 - 1) % 3;
                app.form_focus = anterior;
                colocar_cursor_categoria(app);
            }
        }
        _ => {}
    }
}

/// Maneja la entrada de teclado en el formulario de editar categoría.
pub fn handle_edit_category_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.form_category_name.clear();
            app.input_cursor = 0;
            app.form_focus = 0;
            app.editing_category_id = None;
            app.view = View::Categories;
        }
        KeyCode::Tab | KeyCode::Enter => {
            if app.form_focus == 1 {
                // Botón GUARDAR
                guardar_categoria(app, true);
                return;
            }
            if app.form_focus == 2 {
                // Botón CANCELAR
                app.form_category_name.clear();
                app.input_cursor = 0;
                app.form_focus = 0;
                app.editing_category_id = None;
                app.view = View::Categories;
                return;
            }
            // Avanzar al siguiente campo/botón.
            let siguiente = (app.form_focus + 1) % 3;
            app.form_focus = siguiente;
            colocar_cursor_categoria(app);
        }
        KeyCode::Char(' ') if app.form_focus == 1 => {
            guardar_categoria(app, true);
            return;
        }
        KeyCode::Char(' ') if app.form_focus == 2 => {
            app.form_category_name.clear();
            app.input_cursor = 0;
            app.form_focus = 0;
            app.editing_category_id = None;
            app.view = View::Categories;
            return;
        }
        KeyCode::Char(c)
            if (key.modifiers.is_empty()
                || key.modifiers == crossterm::event::KeyModifiers::SHIFT)
                && app.form_focus == 0 =>
        {
            let cursor = app.input_cursor;
            app.form_category_name.insert(cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::Backspace => {
            if app.form_focus != 0 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let new_cursor = prev_char_boundary(&app.form_category_name, cursor);
            app.form_category_name.remove(new_cursor);
            app.input_cursor = new_cursor;
        }
        KeyCode::Delete => {
            if app.form_focus != 0 {
                return;
            }
            let cursor = app.input_cursor;
            if cursor < app.form_category_name.len() {
                let new_cursor = next_char_boundary(&app.form_category_name, cursor);
                app.form_category_name.remove(cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Left => {
            if app.form_focus != 0 {
                return;
            }
            if app.input_cursor > 0 {
                let cursor = app.input_cursor;
                let new_cursor = prev_char_boundary(&app.form_category_name, cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Right => {
            if app.form_focus != 0 {
                return;
            }
            let cursor = app.input_cursor;
            if cursor < app.form_category_name.len() {
                let new_cursor = next_char_boundary(&app.form_category_name, cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Home => {
            if app.form_focus == 0 {
                app.input_cursor = 0;
            }
        }
        KeyCode::End => {
            if app.form_focus == 0 {
                app.input_cursor = app.form_category_name.len();
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                let siguiente = (app.form_focus + 1) % 3; // campo + 2 botones
                app.form_focus = siguiente;
                colocar_cursor_categoria(app);
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                let anterior = (app.form_focus + 3 - 1) % 3;
                app.form_focus = anterior;
                colocar_cursor_categoria(app);
            }
        }
        _ => {}
    }
}

/// Guarda una categoría (añadir o editar).
fn guardar_categoria(app: &mut App, es_edicion: bool) {
    let nombre = app.form_category_name.trim().to_string();
    if nombre.is_empty() {
        app.status = "El nombre de la categoría no puede estar vacío.".to_string();
        return;
    }

    let ok = if es_edicion {
        if let Some(id) = app.editing_category_id {
            use crate::category::edit as edit_category;
            edit_category(id, nombre).unwrap_or(false)
        } else {
            false
        }
    } else {
        use crate::category::add as add_category;
        add_category(nombre);
        true
    };

    if ok {
        // Recargar categorías desde el archivo.
        use crate::category::list_m as list_categories;
        app.categories = list_categories().unwrap_or_default();
        app.selected_category = app.selected_category.min(app.categories.len().saturating_sub(1));
        app.form_category_name.clear();
        app.input_cursor = 0;
        app.form_focus = 0;
        app.editing_category_id = None;
        app.view = View::Categories;
        app.status = if es_edicion {
            "Categoría actualizada.".to_string()
        } else {
            "Categoría añadida.".to_string()
        };
    } else {
        app.status = "No se pudo guardar la categoría.".to_string();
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

/// Renderiza el diálogo de confirmación para eliminar una categoría,
/// incluyendo advertencia si está en uso.
pub fn render_confirm_delete_category(frame: &mut ratatui::Frame, app: &App) {
    let area = frame.area();

    let dialog_area = Rect {
        x: area.left() + area.width / 4,
        y: area.top() + area.height / 4,
        width: area.width / 2,
        height: 11,
    };

    let (tipo, id) = match &app.delete_confirm {
        Some(DeleteTarget::Category(id)) => ("categoría", *id),
        _ => return,
    };

    let categoria_nombre = match app.categories.iter().find(|c| c.id == id) {
        Some(c) => c.name.clone(),
        None => {
            let lineas = vec![
                Line::from(Span::styled(
                    "Categoría no encontrada.",
                    Style::default().fg(COLOR_DANGER),
                )),
                Line::from(""),
                Line::from(vec![Span::styled(
                    "s = Cerrar",
                    Style::default()
                        .fg(COLOR_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                )]),
            ];
            let parrafo = Paragraph::new(lineas)
                .block(
                    Block::default()
                        .title(format!(" Eliminar {} #{} ", tipo, id))
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(COLOR_DANGER)),
                )
                .alignment(ratatui::layout::Alignment::Center);
            frame.render_widget(parrafo, dialog_area);
            return;
        }
    };

    let es_default = categoria_nombre == "Sin categoría";

    if es_default {
        // No se puede eliminar la por defecto.
        let lineas = vec![
            Line::from(Span::styled(
                "No se puede eliminar la categoría por defecto.",
                Style::default().fg(COLOR_DANGER),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "s = Cerrar",
                    Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
                ),
            ]),
        ];

        let parrafo = Paragraph::new(lineas)
            .block(
                Block::default()
                    .title(format!(" Eliminar {} #{} ", tipo, id))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(COLOR_DANGER)),
            )
            .alignment(ratatui::layout::Alignment::Center);

        frame.render_widget(parrafo, dialog_area);
        return;
    }

    // Comprobar si está en uso sin efectos secundarios (solo lectura).
    // Nunca llamar a category::delete aquí: borraría la categoría al renderizar.
    let en_uso_count = app
        .movements
        .iter()
        .filter(|m| m.category_id == id)
        .count();

    let lineas = if en_uso_count > 0 {
        vec![
            Line::from(Span::styled(
                format!(
                    "La categoría '{}' está en uso por {} movimiento(es).",
                    categoria_nombre, en_uso_count
                ),
                Style::default().fg(COLOR_TEXT),
            )),
            Line::from(Span::styled(
                "Si se elimina, esos movimientos pasarán a 'Sin categoría'.",
                Style::default().fg(COLOR_DIM),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "s = Sí, eliminar y reasignar   ",
                    Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "n = No",
                    Style::default().fg(COLOR_DANGER).add_modifier(Modifier::BOLD),
                ),
            ]),
        ]
    } else {
        vec![
            Line::from(Span::styled(
                format!("¿Está seguro de eliminar la categoría '{}'?", categoria_nombre),
                Style::default().fg(COLOR_TEXT),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "s = Sí   ",
                    Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "n = No",
                    Style::default().fg(COLOR_DANGER).add_modifier(Modifier::BOLD),
                ),
            ]),
        ]
    };

    let parrafo = Paragraph::new(lineas)
        .block(
            Block::default()
                .title(format!(" Eliminar {} #{} ", tipo, id))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(COLOR_DANGER)),
        )
        .alignment(ratatui::layout::Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(parrafo, dialog_area);

    // Línea de estado al pie del diálogo
    let ayuda = Line::from(Span::styled(
        "Pulse una tecla para confirmar o cancelar",
        Style::default().fg(COLOR_DIM),
    ));
    let ayuda_area = Rect {
        x: dialog_area.left(),
        y: dialog_area.bottom().saturating_sub(1),
        width: dialog_area.width,
        height: 1,
    };
    frame.render_widget(ayuda, ayuda_area);
}

/// Maneja la entrada en el diálogo de confirmación de eliminación de categoría.
pub fn handle_confirm_delete_category_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('s') | KeyCode::Char('S') => {
            let id = match app.delete_confirm {
                Some(DeleteTarget::Category(id)) => id,
                _ => {
                    app.view = View::Categories;
                    return;
                }
            };

            let categoria_nombre = app
                .categories
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.name.clone())
                .unwrap_or_default();

            if categoria_nombre == "Sin categoría" {
                app.delete_confirm = None;
                app.view = View::Categories;
                app.status = "No se puede eliminar la categoría por defecto.".to_string();
                return;
            }

            // Verificar si está en uso y reasignar si es necesario.
            use crate::category::delete as delete_category;
            match delete_category(id) {
                Ok(DeleteResult::InUse { count }) => {
                    // Reasignar a "Sin categoría".
                    let default_cat = crate::category::get_default().unwrap_or_else(|_| {
                        crate::category::Category {
                            id: 0,
                            name: "Sin categoría".to_string(),
                            created_at: String::new(),
                        }
                    });
                    let _ = crate::category::delete_with_reassign(id, default_cat.id);
                    use crate::category::list_m as list_categories;
                    app.categories = list_categories().unwrap_or_default();
                    app.selected_category = app.selected_category.min(app.categories.len().saturating_sub(1));
                    app.status = format!(
                        "Categoría eliminada. {} movimiento(es) reasignados a '{}'.",
                        count, default_cat.name
                    );
                }
                Ok(DeleteResult::Deleted) => {
                    use crate::category::list_m as list_categories;
                    app.categories = list_categories().unwrap_or_default();
                    app.selected_category = app.selected_category.min(app.categories.len().saturating_sub(1));
                    app.status = format!("Categoría '#{}' eliminada.", id);
                }
                Ok(DeleteResult::NotFound) => {
                    app.status = "Categoría no encontrada.".to_string();
                }
                Err(_) => {
                    app.status = "No se pudo eliminar la categoría.".to_string();
                }
            }

            app.delete_confirm = None;
            app.view = View::Categories;
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            app.delete_confirm = None;
            app.view = View::Categories;
        }
        _ => {}
    }
}
