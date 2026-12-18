mod budget;
mod storage;
mod tracker;
mod ui;
mod utils;

use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode};
use tracker::list_m;
use ui::{render, render_splash};

fn main() -> std::io::Result<()> {
    let listado = list_m().unwrap_or_default();

    // Inicializar la terminal en modo TUI
    let mut terminal = ratatui::init();

    let result = run_loop(&mut terminal, &listado);

    // Restaurar siempre, tanto en Ok como en Err
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut ratatui::DefaultTerminal,
    listado: &[tracker::Movement],
) -> std::io::Result<()> {
    let mut selected: usize = 0;
    let inicio = Instant::now();
    let duracion_splash = Duration::from_secs(1);

    // bucle de la interfaz
    loop {
        let en_splash = inicio.elapsed() < duracion_splash;

        terminal.draw(|frame| {
            if en_splash {
                render_splash(frame);
            } else {
                render(frame, listado, selected);
            }
        })?;

        // Espera hasta 100 ms por una tecla; si no hay, vuelve a girar
        // para que al cumplir 1 segundo cambie solo al listado.
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Down if !en_splash => {
                        if !listado.is_empty() && selected + 1 < listado.len() {
                            selected += 1;
                        }
                    }
                    KeyCode::Up if !en_splash => {
                        selected = selected.saturating_sub(1);
                    }
                    _ => {}
                }
            }
        }
    }
}