use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

const LOGO: &str = include_str!("../media/logo.txt");

use crate::tracker::Movement;

// 
pub fn render_splash(frame: &mut Frame) {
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

pub fn render(frame: &mut Frame, movements: &[Movement], selected: usize) {
    let lineas: Vec<Line> = movements
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let marca = if i == selected { "> " } else { "  " };
            Line::from(format!(
                "{marca}#{} | {} | {} | {} | ${}",
                m.id, m.date, m.description, m.category, m.amount
            ))
        })
        .collect();

    let bloque = Block::default()
        .title(" Movimientos ")
        .borders(Borders::ALL);

    let parrafo = Paragraph::new(lineas).block(bloque);
    frame.render_widget(parrafo, frame.area());
}