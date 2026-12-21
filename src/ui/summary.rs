use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use chrono::Datelike;
use std::collections::BTreeMap;

use crate::app::App;
use crate::ui::widgets::{COLOR_DANGER, COLOR_DIM, COLOR_SUCCESS};

/// Renderiza el resumen mensual de movimientos agrupados por año-mes.
pub fn render_summary(frame: &mut ratatui::Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(area);

    crate::ui::widgets::render_header(frame, chunks[0], "Resumen mensual", app);

    // Agrupar movimientos por año-mes.
    let mut totales: BTreeMap<(i32, u32), i64> = BTreeMap::new();
    for m in &app.movements {
        if let Ok(fecha) = chrono::NaiveDate::parse_from_str(&m.date, "%Y-%m-%d") {
            *totales.entry((fecha.year(), fecha.month())).or_insert(0) += m.amount;
        }
    }

    let mut lineas: Vec<Line> = vec![];
    for ((anio, mes), total) in totales.iter() {
        let estilo = if *total >= 0 { COLOR_SUCCESS } else { COLOR_DANGER };
        lineas.push(Line::from(vec![
            Span::raw(format!("{anio:04}-{mes:02}:  ")),
            Span::styled(format!("${total}"), Style::default().fg(estilo)),
        ]));
    }
    if lineas.is_empty() {
        lineas.push(Line::from(Span::styled(
            "No hay movimientos registrados.",
            Style::default().fg(COLOR_DIM),
        )));
    }

    let parrafo = Paragraph::new(lineas).block(
        Block::default()
            .title(" Totales por mes ")
            .borders(Borders::ALL),
    );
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
