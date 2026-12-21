use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::{App, DeleteTarget};
use crate::ui::widgets::{COLOR_DANGER, COLOR_DIM, COLOR_PRIMARY, COLOR_TEXT};

/// Renderiza el diálogo emergente de confirmación de eliminación.
/// Se dibuja centrado sobre la pantalla actual.
pub fn render_confirm_delete(frame: &mut ratatui::Frame, app: &App) {
    let area = frame.area();

    // Área centrada del diálogo
    let dialog_area = Rect {
        x: area.left() + area.width / 4,
        y: area.top() + area.height / 3,
        width: area.width / 2,
        height: 7,
    };

    let (tipo, id) = match &app.delete_confirm {
        Some(DeleteTarget::Movement(id)) => ("movimiento", *id),
        Some(DeleteTarget::Budget(id)) => ("presupuesto", *id),
        Some(DeleteTarget::Category(_)) => return, // manejado por categories::render_confirm_delete_category
        None => return,
    };

    let titulo = format!(" Eliminar {} #{} ", tipo, id);
    let mensaje = format!("¿Está seguro de eliminar este {}?", tipo);

    let lineas = vec![
        Line::from(Span::styled(
            &mensaje,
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
    ];

    let parrafo = Paragraph::new(lineas)
        .block(
            Block::default()
                .title(titulo)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(COLOR_DANGER)),
        )
        .alignment(Alignment::Center);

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
