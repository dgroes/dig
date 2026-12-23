use crossterm::event::KeyModifiers;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, BorderType, Paragraph, Wrap},
};
use std::time::Instant;

use crate::app::App;

/// true si las teclas modificadoras corresponden a un carácter escribible.
/// En teclados españoles, AltGr llega como CONTROL+ALT (p. ej. `\`, `@`, `|`).
pub fn es_caracter_escribible(mods: KeyModifiers) -> bool {
    mods.is_empty()
        || mods == KeyModifiers::SHIFT
        || mods == KeyModifiers::ALT
        || mods == (KeyModifiers::CONTROL | KeyModifiers::ALT)
}

// Colores de la interfaz (mensajes en español, código en inglés).
pub const COLOR_PRIMARY: Color = Color::Yellow;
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
    let status_lower = app.status.to_lowercase();
    let status_color = if status_lower.contains("error") || status_lower.contains("inválid") {
        COLOR_DANGER
    } else {
        COLOR_SUCCESS
    };

    let linea = Line::from(vec![
        Span::styled(
            titulo,
            Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
        ),
        Span::raw("   |   "),
        Span::styled(&app.status, Style::default().fg(status_color)),
    ]);
    let parrafo = Paragraph::new(linea).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded),
    );
    frame.render_widget(parrafo, area);
}

/// Renderiza el pie de ayuda centrado.
pub fn render_footer(frame: &mut ratatui::Frame, area: Rect, text: &str) {
    let block = Block::default().borders(Borders::ALL);
    let paragraph = Paragraph::new(Line::from(text))
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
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
