mod storage;
mod tracker;
mod budget;
mod utils;
mod ui;

use tracker::add;
use tracker::list_m;
use tracker::summary;
use tracker::delete;
use tracker::edit;
use tracker::reindex;

use budget::add as another_add;

use crossterm::event::{self, Event, KeyCode};
use ui::render;

fn main() -> std::io::Result<()> {
    
   /*  // Crear registro
    let date = String::from("2026-01-12");
    let description = String::from("Helado");
    let category = String::from("Snack");
    let amount = 640;

    let movimiento = add(date, description, category, amount);

    // `vec!` lista dinámica que puede creacer o encogerse. Vector, similar a una lista `[]`
    let movimientos = vec![movimiento];
    
    println!("{movimientos:?}");
 
 
    println!(""); */

    let listado = list_m().unwrap_or_default();

    //Inicializar la terminal en modo TUI
    let mut terminal = ratatui::init();

    // bucle de la interfaz
     loop {
        // Aquí Ratatui crea `frame` y te lo entrega
        terminal.draw(|frame| {
            render(frame, &listado);
        })?;

        // 3. Esperar a que presiones 'q' para salir (si no, el bucle es infinito)
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break Ok(());
            }
        }
    }

    //println!("{listado:?}");
    
   /*  let sumas = summary(2026, 2);

    println!("{sumas:?}");

    println!("");
    println!("Borrado");
 
    let result = edit(19, Some(String::from("2026-05-12")), Some(String::from("Preservativos")),  Some(String::from("value")),Some(63454));
    println!("{result:?}");
    
    reindex();

    another_add(2025, 11, 3, 300000); */



   /*  match delete(76) {
    Ok(true) => println!("Registro eliminado"),
    Ok(false) => println!("No se encontró registro"),
    Err(e) => eprintln!("Error al acceder al archivo: {e}"), */

}
    /* save_movements(&movimientos);
    
    println!("Movimientos guardados en movements.json");

    let data = load_movements();
    println!("{data:?}") */

    /* let id = next_id(); */
    /* println!("{id:?}"); */
