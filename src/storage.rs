use std::fs;
use std::io::{self, ErrorKind};

use serde::Serialize;
use serde::de::DeserializeOwned;

// Guarda cualquier slice &[T] cuyo tipo T implemente Serialize
pub fn save_document<T: Serialize>(path: &str, data: &[T]) {
    let json = serde_json::to_string_pretty(data).expect("Error al serializar los datos");

    fs::write(path, json).expect("Error al guardar el archivo");
}

// carga un Vec<T> desde cualquier archivo cuyo tipo T implemente DeserializeOwned
pub fn load_document<T: DeserializeOwned>(path: &str) -> Result<Vec<T>, io::Error> {
    match fs::read_to_string(path) {
        // Si existe el fichero: Guardar contenido en variable `data`
        // serde convierte el texto JSON en un Vec<Movement>
        // unwrap: Si está completamente vacío o tiene JSON mal formateado, devuelve el valor por decto de Vec, que es un Vector vacío `Vec::new()`
        Ok(data) => Ok(serde_json::from_str(&data).unwrap_or_default()),

        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::write(path, "[]")?;
            Ok(Vec::new())
        }

        Err(e) => panic!("Error inesperado al leer el archivo: {e}"),
    }
}

// to_string_pretty: Convierte datos en un String con formato JSON ordenado, con saltos de líneas y sangrías
/* pub fn save_movements(movements: &[Movement]) {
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
 */