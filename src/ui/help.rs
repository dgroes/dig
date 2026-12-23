use ratatui::{
    layout::{Constraint, Layout, Margin},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
};

use crate::app::App;
use crate::ui::widgets::COLOR_PRIMARY;

/// Renderiza la pantalla de ayuda con los comandos disponibles.
pub fn render_help(frame: &mut ratatui::Frame, app: &mut App) {
    let area = frame.area();
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .split(area);

    crate::ui::widgets::render_header(frame, chunks[0], "Ayuda", app);

    let lineas = vec![
        Line::from(Span::styled(
            "Movimientos (lista principal):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  ↑↓   navegar por la lista")),
        Line::from(Span::raw("  a    añadir movimiento")),
        Line::from(Span::raw("  e    editar movimiento seleccionado")),
        Line::from(Span::raw("  d    eliminar movimiento seleccionado")),
        Line::from(Span::raw("  b    ver presupuestos")),
        Line::from(Span::raw("  c    ver categorías")),
        Line::from(Span::raw("  s    ver resumen mensual")),
        Line::from(Span::raw("  D / f ver datos (rutas y archivos)")),
        Line::from(Span::raw("  h    esta ayuda")),
        Line::from(Span::raw("  q    salir")),
        Line::from(""),
        Line::from(Span::styled(
            "Formulario (añadir / editar):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Tab   siguiente campo")),
        Line::from(Span::raw("  ↑↓←→ mover cursor / cambiar campo")),
        Line::from(Span::raw("  Ctrl+S guardar")),
        Line::from(Span::raw("  Esc   cancelar")),
        Line::from(""),
        Line::from(Span::styled(
            "Categorías:",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  ↑↓   navegar por la lista")),
        Line::from(Span::raw("  a    añadir categoría")),
        Line::from(Span::raw("  e    editar categoría seleccionada")),
        Line::from(Span::raw("  d    eliminar categoría seleccionada")),
        Line::from(Span::raw("  b    volver a movimientos")),
        Line::from(""),
        Line::from(Span::styled(
            "Presupuestos:",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  a    añadir presupuesto")),
        Line::from(Span::raw("  d    eliminar presupuesto seleccionado")),
        Line::from(""),
        Line::from(Span::styled(
            "Formulario (añadir / editar movimiento):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Tab / ↑↓  cambiar campo")),
        Line::from(Span::raw("  ←→        cambiar categoría (desplegable)")),
        Line::from(Span::raw("  Ctrl+S    guardar")),
        Line::from(Span::raw("  Esc       cancelar")),
        Line::from(""),
        Line::from(Span::styled(
            "Formulario (añadir / editar categoría):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Tab / ↑↓  cambiar campo")),
        Line::from(Span::raw("  Enter     activar botón")),
        Line::from(Span::raw("  Esc       cancelar")),
        Line::from(""),
        Line::from(Span::styled(
            "Formulario (añadir presupuesto):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Campos    Mes (YYYY-MM) y Monto")),
        Line::from(Span::raw("  Tab / ↑↓  cambiar campo")),
        Line::from(Span::raw("  Ctrl+S    guardar")),
        Line::from(Span::raw("  Esc       cancelar")),
        Line::from(""),
        Line::from(Span::styled(
            "Datos (carpeta y archivos JSON):",
            Style::default()
                .fg(COLOR_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Campos    Carpeta, movimientos, presupuestos y categorías")),
        Line::from(Span::raw("  Tab / ↑↓  cambiar campo")),
        Line::from(Span::raw("  ←→        mover cursor")),
        Line::from(Span::raw("  Ctrl+S    guardar y recargar datos")),
        Line::from(Span::raw("  Esc       cancelar")),
    ];

    let body_area = chunks[1];
    let inner_width = body_area.width.saturating_sub(2).max(1);
    let inner_height = body_area.height.saturating_sub(2);

    // Estimación con wrap para que el tope de scroll no quede corto al hacer zoom.
    let wrapped_lines: u16 = lineas
        .iter()
        .map(|line| {
            let width = line.width().max(1) as u16;
            width.div_ceil(inner_width)
        })
        .sum();

    let max_scroll = wrapped_lines.saturating_sub(inner_height);
    if app.help_scroll > max_scroll {
        app.help_scroll = max_scroll;
    }

    let parrafo = Paragraph::new(lineas)
        .block(Block::default().title(" Ayuda ").borders(Borders::ALL))
        .wrap(Wrap { trim: true })
        .scroll((app.help_scroll, 0));
    frame.render_widget(parrafo, body_area);

    if max_scroll > 0 {
        let mut scrollbar_state =
            ScrollbarState::new(max_scroll as usize).position(app.help_scroll as usize);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("▲"))
            .end_symbol(Some("▼"));
        let scrollbar_area = body_area.inner(Margin {
            vertical: 1,
            horizontal: 0,
        });
        frame.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);
    }

    crate::ui::widgets::render_footer(
        frame,
        chunks[2],
        "b volver a movimientos  ·  q salir",
    );
}