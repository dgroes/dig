mod tracker;
use tracker::add;

mod storage;
use storage::load_movements;
use storage::save_movements;

fn main() {
    
    // Crear registro
    let date = String::from("2026-01-12");
    let description = String::from("Helado");
    let category = String::from("Snack");
    let amount = 640;

    let movimiento = add(date, description, category, amount);

    // `vec!` lista dinámica que puede creacer o encogerse. Vector, similar a una lista `[]`
    let movimientos = vec![movimiento];
    save_movements(&movimientos);

    println!("Movimientos guardados en movements.json");

    let data = load_movements();
    println!("{data:?}")

    /* let id = next_id(); */
    /* println!("{id:?}"); */
}
