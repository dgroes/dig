use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::app::{App, View};
use crate::tracker::Movement;
use crate::ui::widgets::{COLOR_DANGER, COLOR_DIM, COLOR_PRIMARY, COLOR_SUCCESS, COLOR_TEXT};

/// Devuelve el String del campo en foco (sin mover nada).
fn campo_en_foco(app: &App) -> &String {
    match app.form_focus {
        0 => &app.form_date,
        1 => &app.form_desc,
        2 => &app.form_category,
        _ => &app.form_amount,
    }
}

/// Devuelve el String del campo en foco (mutable).
fn campo_en_foco_mut(app: &mut App) -> &mut String {
    match app.form_focus {
        0 => &mut app.form_date,
        1 => &mut app.form_desc,
        2 => &mut app.form_category,
        _ => &mut app.form_amount,
    }
}

/// Coloca el cursor al final del campo enfocado (o en 0 si el foco es un botón).
fn colocar_cursor_en_foco(app: &mut App) {
    let cursor = if app.form_focus < 4 {
        campo_en_foco(app).len()
    } else {
        0
    };
    app.input_cursor = cursor;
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

/// Limpia el formulario (campos y cursor).
/// No cambia la vista: quien llama debe decidir a dónde volver.
pub fn limpiar_formulario(app: &mut App) {
    app.form_date.clear();
    app.form_desc.clear();
    app.form_category.clear();
    app.form_category_id = 0;
    app.form_amount.clear();
    app.form_focus = 0;
    app.input_value.clear();
    app.input_cursor = 0;
    app.editing_id = None;
}

/// Rellena el formulario con los datos de un movimiento existente.
pub fn rellenar_formulario(app: &mut App, m: &Movement) {
    app.form_date = m.date.clone();
    app.form_desc = m.description.clone();
    app.form_category_id = m.category_id;
    app.form_category = app
        .categories
        .iter()
        .find(|c| c.id == m.category_id)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Sin categoría".to_string());
    app.form_amount = m.amount.to_string();
    app.form_focus = 0;
    app.input_value = m.date.clone();
    // input_cursor almacena el offset en BYTES (no en caracteres).
    app.input_cursor = m.date.len();
    app.editing_id = Some(m.id);

    // Buscar el índice de la categoría en la lista de categorías.
    app.form_category_index = app
        .categories
        .iter()
        .position(|c| c.id == m.category_id)
        .unwrap_or(0);
}

/// Guarda el formulario (alta o edición).
fn enviar_formulario(app: &mut App, es_edicion: bool) {
    // Los campos ya se escriben directamente, no hay buffer pendiente.
    let fecha = app.form_date.trim().to_string();
    let descripcion = app.form_desc.trim().to_string();
    let categoria_id = app.form_category_id;
    let monto: i64 = match app.form_amount.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            app.status = "Monto inválido. Use un número entero.".to_string();
            return;
        }
    };

    let fecha = if fecha.trim().is_empty() {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    } else {
        fecha.trim().to_string()
    };

    let mut faltantes = Vec::new();
    if descripcion.trim().is_empty() {
        faltantes.push("descripción");
    }
    if app.form_category_id == 0 {
        faltantes.push("categoría");
    }

    if !faltantes.is_empty() {
        app.status = format!("Complete: {}.", faltantes.join(", "));
        return;
    }

    let ok = if es_edicion {
        if let Some(id) = app.editing_id {
            use crate::tracker::edit as edit_movement;
            edit_movement(
                id,
                Some(fecha),
                Some(descripcion),
                Some(categoria_id),
                Some(monto),
            )
            .unwrap_or(false)
        } else {
            false
        }
    } else {
        use crate::tracker::add as add_movement;
        add_movement(fecha, descripcion, categoria_id, monto);
        true
    };

    if ok {
        // Recargar datos desde el archivo.
        use crate::tracker::list_m as list_movements;
        app.movements = list_movements().unwrap_or_default();
        app.selected = app.selected.min(app.movements.len().saturating_sub(1));
        app.list_scroll = 0;
        limpiar_formulario(app);
        app.view = View::Movements;
        app.status = if es_edicion {
            "Movimiento actualizado.".to_string()
        } else {
            "Movimiento añadido.".to_string()
        };
    } else {
        app.status = "No se pudo guardar el movimiento.".to_string();
    }
}

/// Renderiza el formulario de añadir/editar movimiento.
pub fn render_form(frame: &mut ratatui::Frame, app: &App, titulo: &str, editing_id: Option<u64>) {
    let areas = Layout::vertical([
        Constraint::Length(4), // título (título/estado + info de edición)
        Constraint::Length(1), // fecha
        Constraint::Length(1), // descripción
        Constraint::Length(1), // categoría
        Constraint::Length(1), // monto
        Constraint::Length(1), // separador
        Constraint::Length(3), // botones
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], titulo, app);

    let campos = [
        ("Fecha (YYYY-MM-DD):", &app.form_date, "2026-12-21"),
        ("Descripción:", &app.form_desc, "ej. Helado"),
        (
            "Categoría:",
            &app.form_category,
            if app.categories.is_empty() {
                "ej. Snack"
            } else {
                "▼ categorías"
            },
        ),
        ("Monto:", &app.form_amount, "ej. 640"),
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
        let parrafo =
            Paragraph::new(Line::from(Span::styled(texto, estilo))).wrap(Wrap { trim: true });
        frame.render_widget(parrafo, areas[i + 1]);

        // Colocar el cursor al final del valor del campo enfocado.
        // input_cursor está en bytes, es lo que set_cursor_position espera.
        if focused {
            let x = areas[i + 1].left() + 20 + 1 + app.input_cursor as u16;
            frame.set_cursor_position((x, areas[i + 1].top()));
        }
    }

    // Botones.
    let btn_guardar = if app.form_focus == 4 {
        "▶ GUARDAR"
    } else {
        "  GUARDAR  "
    };
    let btn_cancelar = if app.form_focus == 5 {
        "▶ CANCELAR"
    } else {
        "  CANCELAR  "
    };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default()
                .fg(if app.form_focus == 4 {
                    Color::Black
                } else {
                    COLOR_TEXT
                })
                .bg(if app.form_focus == 4 {
                    COLOR_SUCCESS
                } else {
                    Color::Black
                }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default()
                .fg(if app.form_focus == 5 {
                    Color::Black
                } else {
                    COLOR_TEXT
                })
                .bg(if app.form_focus == 5 {
                    COLOR_DANGER
                } else {
                    Color::Black
                }),
        ),
    ]);
    frame.render_widget(botones, areas[6]);

    if let Some(id) = editing_id {
        let info = Line::from(Span::styled(
            format!("Editando movimiento #{id}"),
            Style::default().fg(COLOR_DIM),
        ));
        let info_area = Rect {
            x: areas[0].left() + 2,
            y: areas[0].top() + 2,
            width: areas[0].width.saturating_sub(4),
            height: 1,
        };
        frame.render_widget(info, info_area);
    }
}

/// Maneja la entrada de teclado en el formulario (añadir / editar).
/// El cursor (input_cursor) almacena el offset en BYTES dentro del string.
pub fn handle_form_input(app: &mut App, key: KeyEvent) {
    let es_edicion = app.view == View::EditMovement;

    match key.code {
        KeyCode::Esc => {
            limpiar_formulario(app);
            app.view = View::Movements;
        }
        KeyCode::Tab | KeyCode::Enter => {
            // Si el foco está en un botón, Enter activa el botón.
            if app.form_focus == 4 {
                // Botón GUARDAR
                enviar_formulario(app, es_edicion);
                return;
            }
            if app.form_focus == 5 {
                // Botón CANCELAR
                limpiar_formulario(app);
                app.view = View::Movements;
                return;
            }
            // Avanzar al siguiente campo.
            let siguiente = (app.form_focus + 1) % 6; // 4 campos + 2 botones
            app.form_focus = siguiente;
            colocar_cursor_en_foco(app);
        }
        KeyCode::Char(' ') if app.form_focus == 4 => {
            enviar_formulario(app, es_edicion);
            return;
        }
        KeyCode::Char(' ') if app.form_focus == 5 => {
            limpiar_formulario(app);
            app.view = View::Movements;
            return;
        }
        KeyCode::Char(c)
            if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
        {
            if app.form_focus == 2 || app.form_focus >= 4 {
                // Categoría es desplegable y los botones no son editables.
                return;
            }
            if app.form_focus == 3 {
                let campo = campo_en_foco(app);
                let es_signo_valido = c == '-' && app.input_cursor == 0 && !campo.contains('-');
                if !c.is_ascii_digit() && !es_signo_valido {
                    return;
                }
            }
            let cursor = app.input_cursor;
            campo_en_foco_mut(app).insert(cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::BackTab => {
            let anterior = (app.form_focus + 6 - 1) % 6;
            app.form_focus = anterior;
            colocar_cursor_en_foco(app);
        }
        KeyCode::Backspace => {
            if app.form_focus == 2 || app.form_focus >= 4 {
                return;
            }
            if app.input_cursor > 0 {
                let cursor = app.input_cursor;
                let campo = campo_en_foco(app);
                let new_cursor = prev_char_boundary(campo, cursor);
                let _ = campo;
                campo_en_foco_mut(app).remove(new_cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Delete => {
            if app.form_focus == 2 || app.form_focus >= 4 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_en_foco(app);
            if cursor < campo.len() {
                let new_cursor = next_char_boundary(campo, cursor);
                let _ = campo;
                campo_en_foco_mut(app).remove(cursor);
                app.input_cursor = new_cursor;
            }
        }
        KeyCode::Left => {
            if app.form_focus >= 4 {
                return;
            }
            if app.form_focus != 2 {
                if app.input_cursor > 0 {
                    let cursor = app.input_cursor;
                    let campo = campo_en_foco(app);
                    let new_cursor = prev_char_boundary(campo, cursor);
                    let _ = campo;
                    app.input_cursor = new_cursor;
                }
            } else if !app.categories.is_empty() {
                // Desplegable de categorías: ir a la anterior.
                if app.form_category_index == 0 {
                    app.form_category_index = app.categories.len() - 1;
                } else {
                    app.form_category_index -= 1;
                }
                let cat = &app.categories[app.form_category_index];
                app.form_category_id = cat.id;
                app.form_category = cat.name.clone();
            }
        }
        KeyCode::Right => {
            if app.form_focus >= 4 {
                return;
            }
            if app.form_focus != 2 {
                let cursor = app.input_cursor;
                let campo = campo_en_foco(app);
                if cursor < campo.len() {
                    let new_cursor = next_char_boundary(campo, cursor);
                    let _ = campo;
                    app.input_cursor = new_cursor;
                }
            } else if !app.categories.is_empty() {
                // Desplegable de categorías: ir a la siguiente.
                app.form_category_index = (app.form_category_index + 1) % app.categories.len();
                let cat = &app.categories[app.form_category_index];
                app.form_category_id = cat.id;
                app.form_category = cat.name.clone();
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                let siguiente = (app.form_focus + 1) % 6; // 4 campos + 2 botones
                app.form_focus = siguiente;
                colocar_cursor_en_foco(app);
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                let anterior = (app.form_focus + 6 - 1) % 6;
                app.form_focus = anterior;
                colocar_cursor_en_foco(app);
            }
        }
        KeyCode::Home => {
            if app.form_focus >= 4 || app.form_focus == 2 {
                return;
            }
            app.input_cursor = 0;
        }
        KeyCode::End => {
            if app.form_focus >= 4 || app.form_focus == 2 {
                return;
            }
            let campo = campo_en_foco(app);
            app.input_cursor = campo.len();
        }
        KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => {
            enviar_formulario(app, es_edicion);
        }
        _ => {}
    }
}
