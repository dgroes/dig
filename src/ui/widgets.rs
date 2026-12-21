use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Paragraph},
};
use std::time::Instant;

use crate::app::App;

// Colores de la interfaz (mensajes en español, código en inglés).
pub const COLOR_PRIMARY: Color = Color::Cyan;
pub const COLOR_SUCCESS: Color = Color::Green;
pub const COLOR_DANGER: Color = Color::Red;
pub const COLOR_TEXT: Color = Color::White;
pub const COLOR_DIM: Color = Color::DarkGray;

/// Renderiza el logo de bienvenida (splash screen).
pub fn render_splash(frame: &mut ratatui::Frame) {
    const LOGO: &str = include_str!("../../media/logo.txt");

    let alto_logo = LOGO.lines().count() as u16;
    let [_, centro, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(alto_logo),
        Constraint::Fill(1),
    ])
    .areas(frame.area());

    let titulo = Paragraph::new(LOGO).alignment(Alignment::Center);
    frame.render_widget(titulo, centro);
}

/// Renderiza el encabezado de cada pantalla con título y estado.
pub fn render_header(frame: &mut ratatui::Frame, area: Rect, titulo: &str, app: &App) {
    let linea = Line::from(vec![
        Span::styled(
            titulo,
            Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
        ),
        Span::raw("   |   "),
        Span::styled(
            &app.status,
            Style::default().fg(if app.status.contains("error")
                || app.status.contains("inválido")
            {
                COLOR_DANGER
            } else {
                COLOR_SUCCESS
            }),
        ),
    ]);
    let parrafo = Paragraph::new(linea).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );
    frame.render_widget(parrafo, area);
}

/// Renderiza el pie de ayuda centrado.
pub fn render_footer(frame: &mut ratatui::Frame, area: Rect, ayuda: &str) {
    let parrafo = Paragraph::new(Line::from(Span::styled(
        ayuda,
        Style::default().fg(COLOR_DIM),
    )))
    .alignment(Alignment::Center);
    frame.render_widget(parrafo, area);
}

/// Devuelve true si pasó suficiente tiempo desde la última navegación ↑↓.
/// Evita que un toque del teclado (con repetición del SO) salte varias filas.
pub fn puede_navegar(app: &mut App) -> bool {
    let ahora = Instant::now();
    let listo = match app.last_nav {
        Some(ultimo) => ahora.duration_since(ultimo) >= crate::app::NAV_COOLDOWN,
        None => true,
    };
    if listo {
        app.last_nav = Some(ahora);
    }
    listo
}

/// Devuelve true si pasó suficiente tiempo desde la última acción de cambio de vista.
/// Evita que una tecla repetida abra y cierre una pantalla de inmediato.
pub fn puede_accionar(app: &mut App) -> bool {
    let ahora = Instant::now();
    let listo = match app.last_action {
        Some(ultimo) => ahora.duration_since(ultimo) >= crate::app::ACTION_COOLDOWN,
        None => true,
    };
    if listo {
        app.last_action = Some(ahora);
    }
    listo
}
