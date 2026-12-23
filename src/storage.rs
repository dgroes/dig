use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Crea la carpeta padre de un fichero si no existe.
fn ensure_parent_dir(path: &str) {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
}

// Guarda cualquier slice &[T] cuyo tipo T implemente Serialize
pub fn save_document<T: Serialize>(path: &str, data: &[T]) {
    let json = serde_json::to_string_pretty(data).expect("Error al serializar los datos");

    ensure_parent_dir(path);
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
            ensure_parent_dir(path);
            fs::write(path, "[]")?;
            Ok(Vec::new())
        }

        Err(e) => panic!("Error inesperado al leer el archivo: {e}"),
    }
}