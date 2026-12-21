use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::App;
use crate::ui::widgets::COLOR_PRIMARY;

/// Renderiza la pantalla de ayuda con los comandos disponibles.
pub fn render_help(frame: &mut ratatui::Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(area);

    crate::ui::widgets::render_header(frame, chunks[0], "Ayuda", app);

    let lineas = vec![
        Line::from(Span::styled(
            "Movimientos (lista principal):",
            Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  ↑↓   navegar por la lista")),
        Line::from(Span::raw("  a    añadir movimiento")),
        Line::from(Span::raw("  e    editar movimiento seleccionado")),
        Line::from(Span::raw("  d    eliminar movimiento seleccionado")),
        Line::from(Span::raw("  b    ver presupuestos")),
        Line::from(Span::raw("  s    ver resumen mensual")),
        Line::from(Span::raw("  h    esta ayuda")),
        Line::from(Span::raw("  q    salir")),
        Line::from(""),
        Line::from(Span::styled(
            "Formulario (añadir / editar):",
            Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  Tab   siguiente campo")),
        Line::from(Span::raw("  ↑↓←→ mover cursor / cambiar campo")),
        Line::from(Span::raw("  Ctrl+S guardar")),
        Line::from(Span::raw("  Esc   cancelar")),
        Line::from(""),
        Line::from(Span::styled(
            "Presupuestos:",
            Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::raw("  a    añadir presupuesto (usa el campo Monto)")),
        Line::from(Span::raw("  d    eliminar presupuesto seleccionado")),
    ];

    let parrafo = Paragraph::new(lineas)
        .block(Block::default().title(" Ayuda ").borders(Borders::ALL))
        .wrap(Wrap { trim: true });
    frame.render_widget(parrafo, chunks[1]);

    crate::ui::widgets::render_footer(
        frame,
        Rect {
            x: area.left(),
            y: area.bottom() - 3,
            width: area.width,
            height: 3,
        },
        "b volver a movimientos  ·  q salir",
    );
}
