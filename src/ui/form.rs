use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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

/// Limpia el formulario (campos y cursor).
/// No cambia la vista: quien llama debe decidir a dónde volver.
pub fn limpiar_formulario(app: &mut App) {
    app.form_date.clear();
    app.form_desc.clear();
    app.form_category.clear();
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
    app.form_category = m.category.clone();
    app.form_amount = m.amount.to_string();
    app.form_focus = 0;
    app.input_value = m.date.clone();
    app.input_cursor = m.date.chars().count();
    app.editing_id = Some(m.id);
}

/// Guarda el formulario (alta o edición).
fn enviar_formulario(app: &mut App, es_edicion: bool) {
    // Guardar el campo actual antes de validar.
    *campo_en_foco_mut(app) = app.input_value.clone();

    let fecha = app.form_date.trim().to_string();
    let descripcion = app.form_desc.trim().to_string();
    let categoria = app.form_category.trim().to_string();
    let monto: i64 = match app.form_amount.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            app.status = "Monto inválido. Use un número entero.".to_string();
            return;
        }
    };

    if fecha.is_empty() || descripcion.is_empty() || categoria.is_empty() {
        app.status = "Complete fecha, descripción y categoría.".to_string();
        return;
    }

    let ok = if es_edicion {
        if let Some(id) = app.editing_id {
            use crate::tracker::edit as edit_movement;
            edit_movement(id, Some(fecha), Some(descripcion), Some(categoria), Some(monto))
                .unwrap_or(false)
        } else {
            false
        }
    } else {
        use crate::tracker::add as add_movement;
        add_movement(fecha, descripcion, categoria, monto);
        true
    };

    if ok {
        // Recargar datos desde el archivo.
        use crate::tracker::list_m as list_movements;
        app.movements = list_movements().unwrap_or_default();
        app.selected = app.selected.min(app.movements.len().saturating_sub(1));
        app.list_scroll = 0;
        limpiar_formulario(app);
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
        Constraint::Length(3),   // título
        Constraint::Length(1),   // fecha
        Constraint::Length(1),   // descripción
        Constraint::Length(1),   // categoría
        Constraint::Length(1),   // monto
        Constraint::Length(1),   // separador
        Constraint::Length(3),   // botones
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], titulo, app);

    let campos = [
        ("Fecha (YYYY-MM-DD):", &app.form_date, "2026-12-21"),
        ("Descripción:", &app.form_desc, "ej. Helado"),
        ("Categoría:", &app.form_category, "ej. Snack"),
        ("Monto:", &app.form_amount, "ej. 640"),
    ];

    for (i, (etiqueta, valor, placeholder)) in campos.iter().enumerate() {
        let focused = app.form_focus == i;
        // Si el campo está en foco, se muestra el input de trabajo; si no, el valor real.
        let texto_valor = if focused {
            &app.input_value
        } else {
            *valor
        };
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

        // Colocar el cursor al final del valor del campo enfocado.
        if focused {
            let x = areas[i + 1].left() + 20 + 1 + texto_valor.chars().count() as u16;
            frame.set_cursor_position((x, areas[i + 1].top()));
        }
    }

    // Botones.
    let btn_guardar = if app.form_focus == 4 { "▶ GUARDAR" } else { "  GUARDAR  " };
    let btn_cancelar = if app.form_focus == 5 { "▶ CANCELAR" } else { "  CANCELAR  " };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default().fg(if app.form_focus == 4 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 4 { COLOR_SUCCESS } else { Color::Black }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default().fg(if app.form_focus == 5 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 5 { COLOR_DANGER } else { Color::Black }),
        ),
    ]);
    frame.render_widget(botones, areas[6]);

    if let Some(id) = editing_id {
        let info = Line::from(Span::styled(
            format!("Editando movimiento #{id}"),
            Style::default().fg(COLOR_DIM),
        ));
        let info_area = Rect {
            x: areas[0].left(),
            y: areas[0].top() + 2,
            width: areas[0].width,
            height: 1,
        };
        frame.render_widget(info, info_area);
    }
}

/// Maneja la entrada de teclado en el formulario (añadir / editar).
pub fn handle_form_input(app: &mut App, key: KeyEvent) {
    let es_edicion = app.view == View::EditMovement;

    match key.code {
        KeyCode::Esc => {
            if crate::ui::widgets::puede_accionar(app) {
                limpiar_formulario(app);
                app.view = View::Movements;
            }
        }
        KeyCode::Tab | KeyCode::Enter => {
            // Al cambiar de campo, guardar el input de trabajo en el campo real.
            *campo_en_foco_mut(app) = app.input_value.clone();
            let siguiente = (app.form_focus + 1) % 6; // 4 campos + 2 botones
            app.form_focus = siguiente;
            app.input_value = campo_en_foco(app).clone();
            app.input_cursor = app.input_value.chars().count();
        }
        KeyCode::BackTab => {
            *campo_en_foco_mut(app) = app.input_value.clone();
            let anterior = (app.form_focus + 6 - 1) % 6;
            app.form_focus = anterior;
            app.input_value = campo_en_foco(app).clone();
            app.input_cursor = app.input_value.chars().count();
        }
        KeyCode::Char(c) if key.modifiers == KeyModifiers::NONE => {
            app.input_value.insert(app.input_cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::Backspace => {
            if app.input_cursor > 0 {
                app.input_cursor -= 1;
                app.input_value.remove(app.input_cursor);
            }
        }
        KeyCode::Delete => {
            if app.input_cursor < app.input_value.chars().count() {
                app.input_value.remove(app.input_cursor);
            }
        }
        KeyCode::Left => {
            app.input_cursor = app.input_cursor.saturating_sub(1);
        }
        KeyCode::Right => {
            app.input_cursor = (app.input_cursor + 1).min(app.input_value.chars().count());
        }
        KeyCode::Home => {
            app.input_cursor = 0;
        }
        KeyCode::End => {
            app.input_cursor = app.input_value.chars().count();
        }
        KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => {
            if crate::ui::widgets::puede_accionar(app) {
                enviar_formulario(app, es_edicion);
            }
        }
        _ => {}
    }
}
