mod storage;
mod tracker;

use tracker::add;
use tracker::list_m;
use tracker::summary;
use tracker::delete;


fn main() {
    
    // Crear registro
    let date = String::from("2026-01-12");
    let description = String::from("Helado");
    let category = String::from("Snack");
    let amount = 640;

    let movimiento = add(date, description, category, amount);

    // `vec!` lista dinámica que puede creacer o encogerse. Vector, similar a una lista `[]`
    let movimientos = vec![movimiento];
    
    println!("{movimientos:?}");
 
 
    println!("");

    let listado = list_m();

    //println!("{listado:?}");
    
    let sumas = summary(2026, 2);

    println!("{sumas:?}");

    println!("");
    println!("Borrado");

    

    match delete(76) {
    Ok(true) => println!("Registro eliminado"),
    Ok(false) => println!("No se encontró registro"),
    Err(e) => eprintln!("Error al acceder al archivo: {e}"),
}
    /* save_movements(&movimientos);
    
    println!("Movimientos guardados en movements.json");

    let data = load_movements();
    println!("{data:?}") */

    /* let id = next_id(); */
    /* println!("{id:?}"); */
}
