use ratatui::Frame;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::tracker::Movement;

pub fn render(frame: &mut Frame, movements: &[Movement]) {
    // Convertimos cada Movement en una Line de texto
    let lineas: Vec<Line> = movements
        .iter()
        .map(|m| {
            Line::from(format!(
                "#{} | {} | {} | {} | ${}",
                m.id, m.date, m.description, m.category, m.amount
            ))
        })
        .collect();

    let parrafo = Paragraph::new(lineas);
    frame.render_widget(parrafo, frame.area());
}
