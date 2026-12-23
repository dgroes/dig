use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, View};
use crate::config::{self, DataConfig};
use crate::ui::widgets::{COLOR_DANGER, COLOR_PRIMARY, COLOR_SUCCESS, COLOR_TEXT};

const LABEL_WIDTH: usize = 22;

/// Abre la pantalla de configuración de datos cargando la configuración actual.
pub fn abrir_datos(app: &mut App) {
    let cfg = config::current();
    app.data_dir = cfg.dir;
    app.data_movements_file = cfg.movements_file;
    app.data_budgets_file = cfg.budgets_file;
    app.data_categories_file = cfg.categories_file;
    app.form_focus = 0;
    app.input_cursor = app.data_dir.len();
    app.view = View::Data;
}

/// Renderiza la pantalla de configuración de rutas y archivos de datos.
pub fn render_data(frame: &mut ratatui::Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3), // título
        Constraint::Length(1), // carpeta
        Constraint::Length(1), // movimientos
        Constraint::Length(1), // presupuestos
        Constraint::Length(1), // categorías
        Constraint::Length(1), // separador
        Constraint::Length(3), // botones
    ])
    .split(frame.area());

    crate::ui::widgets::render_header(frame, areas[0], "Datos", app);

    let campos = [
        ("Carpeta:", &app.data_dir, "data"),
        ("Archivo movimientos:", &app.data_movements_file, "movements.json"),
        ("Archivo presupuestos:", &app.data_budgets_file, "budgets.json"),
        ("Archivo categorías:", &app.data_categories_file, "categories.json"),
    ];

    for (i, (etiqueta, valor, placeholder)) in campos.iter().enumerate() {
        let focused = app.form_focus == i;
        let mostrar = if valor.is_empty() {
            placeholder.to_string()
        } else {
            (*valor).clone()
        };
        let texto = format!("{etiqueta:<width$} {mostrar}", width = LABEL_WIDTH);
        let estilo = if focused {
            Style::default().bg(COLOR_PRIMARY).fg(Color::Black)
        } else {
            Style::default()
        };
        let parrafo = Paragraph::new(Line::from(Span::styled(texto, estilo)));
        frame.render_widget(parrafo, areas[i + 1]);

        if focused {
            let x = areas[i + 1].left() + LABEL_WIDTH as u16 + 1 + app.input_cursor as u16;
            frame.set_cursor_position((x, areas[i + 1].top()));
        }
    }

    // Botones.
    let btn_guardar = if app.form_focus == 4 { "▶ GUARDAR" } else { "  GUARDAR  " };
    let btn_cancelar = if app.form_focus == 5 { "▶ CANCELAR" } else { "  CANCELAR  " };
    let botones = Line::from(vec![
        Span::styled(
            btn_guardar,
            Style::default()
                .fg(if app.form_focus == 4 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 4 { COLOR_SUCCESS } else { Color::Black }),
        ),
        Span::raw("   "),
        Span::styled(
            btn_cancelar,
            Style::default()
                .fg(if app.form_focus == 5 { Color::Black } else { COLOR_TEXT })
                .bg(if app.form_focus == 5 { COLOR_DANGER } else { Color::Black }),
        ),
    ]);
    frame.render_widget(botones, areas[6]);
}

/// Maneja la entrada de teclado en la pantalla de Datos.
pub fn handle_data_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            cancelar_datos(app);
        }
        KeyCode::Tab | KeyCode::Enter => {
            if app.form_focus == 4 {
                guardar_datos(app);
                return;
            }
            if app.form_focus == 5 {
                cancelar_datos(app);
                return;
            }
            app.form_focus = (app.form_focus + 1) % 6;
            colocar_cursor(app);
        }
        KeyCode::Char(' ') if app.form_focus == 4 => {
            guardar_datos(app);
        }
        KeyCode::Char(' ') if app.form_focus == 5 => {
            cancelar_datos(app);
        }
        KeyCode::Char(c)
            if crate::ui::widgets::es_caracter_escribible(key.modifiers)
                && app.form_focus < 4 =>
        {
            let cursor = app.input_cursor;
            campo_actual_mut(app).insert(cursor, c);
            app.input_cursor += c.len_utf8();
        }
        KeyCode::Backspace => {
            if app.form_focus >= 4 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_actual(app);
            let new_cursor = prev_char_boundary(campo, cursor);
            campo_actual_mut(app).remove(new_cursor);
            app.input_cursor = new_cursor;
        }
        KeyCode::Delete => {
            if app.form_focus >= 4 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_actual(app);
            if cursor < campo.len() {
                campo_actual_mut(app).remove(cursor);
                app.input_cursor = cursor;
            }
        }
        KeyCode::Left => {
            if app.form_focus >= 4 || app.input_cursor == 0 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_actual(app);
            app.input_cursor = prev_char_boundary(campo, cursor);
        }
        KeyCode::Right => {
            if app.form_focus >= 4 {
                return;
            }
            let cursor = app.input_cursor;
            let campo = campo_actual(app);
            if cursor < campo.len() {
                app.input_cursor = next_char_boundary(campo, cursor);
            }
        }
        KeyCode::Home => {
            if app.form_focus < 4 {
                app.input_cursor = 0;
            }
        }
        KeyCode::End => {
            if app.form_focus < 4 {
                app.input_cursor = campo_actual(app).len();
            }
        }
        KeyCode::Down => {
            if crate::ui::widgets::puede_navegar(app) {
                app.form_focus = (app.form_focus + 1) % 6;
                colocar_cursor(app);
            }
        }
        KeyCode::Up => {
            if crate::ui::widgets::puede_navegar(app) {
                app.form_focus = (app.form_focus + 5) % 6;
                colocar_cursor(app);
            }
        }
        KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => {
            guardar_datos(app);
        }
        _ => {}
    }
}

/// Vuelve a movimientos sin guardar los cambios del formulario.
fn cancelar_datos(app: &mut App) {
    app.form_focus = 0;
    app.input_cursor = 0;
    app.view = View::Movements;
    app.selected = app.selected.min(app.movements.len().saturating_sub(1));
}

/// Valida, guarda la configuración y recarga los datos desde los nuevos ficheros.
fn guardar_datos(app: &mut App) {
    let cfg = DataConfig {
        dir: app.data_dir.clone(),
        movements_file: app.data_movements_file.clone(),
        budgets_file: app.data_budgets_file.clone(),
        categories_file: app.data_categories_file.clone(),
    };

    if let Err(e) = config::save(cfg) {
        app.status = format!("Error al guardar la configuración: {e}");
        return;
    }

    // Reflejar en el formulario la configuración normalizada (trim, extensión .json).
    let saved = config::current();
    app.data_dir = saved.dir;
    app.data_movements_file = saved.movements_file;
    app.data_budgets_file = saved.budgets_file;
    app.data_categories_file = saved.categories_file;

    if let Err(e) = app.reload_data() {
        app.status = format!("Error al cargar los datos: {e}");
        return;
    }

    app.form_focus = 0;
    app.input_cursor = app.data_dir.len();
    app.status = "Datos guardados y cargados.".to_string();
}

/// Coloca el cursor al final del campo activo o en 0 si el foco está en un botón.
fn colocar_cursor(app: &mut App) {
    let cursor = if app.form_focus < 4 {
        campo_actual(app).len()
    } else {
        0
    };
    app.input_cursor = cursor;
}

/// Devuelve el campo de texto activo del formulario de datos.
fn campo_actual(app: &App) -> &String {
    match app.form_focus {
        0 => &app.data_dir,
        1 => &app.data_movements_file,
        2 => &app.data_budgets_file,
        _ => &app.data_categories_file,
    }
}

/// Devuelve el campo de texto activo del formulario de datos (mutable).
fn campo_actual_mut(app: &mut App) -> &mut String {
    match app.form_focus {
        0 => &mut app.data_dir,
        1 => &mut app.data_movements_file,
        2 => &mut app.data_budgets_file,
        _ => &mut app.data_categories_file,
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
        .chars()
        .next()
        .map(|c| byte_idx + c.len_utf8())
        .unwrap_or(s.len())
}
