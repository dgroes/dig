use std::fs;
use std::io::{self, ErrorKind};

// Manejo de ficheros
use crate::budget::Budget;
use crate::tracker::Movement; // Llamar tracker.rs desde la raíz con "crate"

// to_string_pretty: Convierte datos en un String con formato JSON ordenado, con saltos de líneas y sangrías
pub fn save_movements(movements: &[Movement]) {
    let json =
        serde_json::to_string_pretty(movements).expect("Error al serializar los movimientos");

    fs::write("movements.json", json).expect("Error al guardar el archivo");
}

pub fn load_movements() -> Result<Vec<Movement>, io::Error> {
    match fs::read_to_string("movements.json") {
        // Si existe el fichero: Guardar contenido en variable `data`
        // serde convierte el texto JSON en un Vec<Movement>
        // unwrap: Si está completamente vacío o tiene JSON mal formateado, devuelve el valor por decto de Vec, que es un Vector vacío `Vec::new()`
        Ok(data) => Ok(serde_json::from_str(&data).unwrap_or_default()),

        // Si el archivo no existe
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::write("movements.json", "[]")?;
            Ok(Vec::new())
        }

        Err(e) => panic!("Error inesperado al leer el archivo: {e}"),
    }
}

//  PRESUPUESTOS
pub fn save_budgets(budgets: &[Budget]) {
    let json = serde_json::to_string_pretty(budgets).expect("Error al serializar los presupuestos");

    fs::write("budgets.json", json).expect("Error al guardar el archivo");
}

pub fn load_budgets() -> Result<Vec<Budget>, io::Error> {
    match fs::read_to_string("budgets.json") {
        Ok(data) => Ok(serde_json::from_str(&data).unwrap_or_default()),

        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::write("budgets.json", "[]")?;
            Ok(Vec::new())
        }

        Err(e) => panic!("Error inesperado al leer el archivo: {e}"),
    }
}
