use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::io::{self};

use crate::config;
use crate::storage::{load_document, save_document};
use crate::utils::{HasId, next_id};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movement {
    pub id: u64,
    pub date: String,
    pub description: String,
    pub category_id: u64,
    pub amount: i64,
    pub created_at: String,
}

impl HasId for Movement {
    fn id(&self) -> u64 {
        self.id
    }
}

pub fn add(date: String, description: String, category_id: u64, amount: i64) -> Movement {
    let path = config::movements_path();
    let movement = Movement {
        id: next_id::<Movement>(&path),
        date,
        description,
        category_id,
        amount,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let mut movements = load_document(&path).unwrap_or_default();

    movements.push(movement.clone());

    save_document(&path, &movements);
    reindex();
    movement
}

pub fn list_m() -> Result<Vec<Movement>, io::Error> {
    load_document(&config::movements_path())
}

pub fn summary(year: i32, month: u32) -> Result<i64, io::Error> {
    let movements: Vec<Movement> = load_document(&config::movements_path())?;

    let mut totals: Vec<i64> = Vec::new();

    for m in &movements {
        if let Ok(date) = NaiveDate::parse_from_str(&m.date, "%Y-%m-%d") {
            if date.month() == month && date.year() == year {
                totals.push(m.amount);
            }
        }
    }

    let sum: i64 = totals.iter().sum();

    Ok(sum)
}

pub fn delete(id: u64) -> Result<bool, io::Error> {
    let path = config::movements_path();
    let mut movements: Vec<Movement> = load_document(&path)?;
    let len_before = movements.len();

    movements.retain(|m| m.id != id);

    let deleted = movements.len() < len_before;
    if deleted {
        save_document(&path, &movements);
    }

    Ok(deleted)
}

pub fn edit(
    id: u64,
    new_date: Option<String>,
    new_desc: Option<String>,
    new_category_id: Option<u64>,
    new_amount: Option<i64>,
) -> Result<bool, io::Error> {
    // El "?" al final, es para desempaquetar un Result
    let path = config::movements_path();
    let mut movements: Vec<Movement> = load_document(&path)?;
    let mut result = false;

    // Se usa &mut para modificar el elemento dentro del vector sin destruirlo
    for m in &mut movements {
        if m.id == id {
            result = true;
            if let Some(ref date) = new_date {
                m.date = date.to_string();
            }
            if let Some(desc) = new_desc {
                m.description = desc;
            }
            if let Some(category_id) = new_category_id {
                m.category_id = category_id;
            }
            if let Some(amount) = new_amount {
                m.amount = amount;
            }
            break;
        }
    }

    if result {
        save_document(&path, &movements);
    }
    Ok(result)
}

pub fn reindex() -> Result<bool, io::Error> {
    let path = config::movements_path();
    let mut movements: Vec<Movement> = load_document(&path)?;
    let mut counter = 1;

    for m in &mut movements {
        m.id = counter;
        counter += 1;
    }

    save_document(&path, &movements);
    // OK(true): Compartimento de éxito, que guarda un bool
    // Err(io::Error) el compartimento de fallo, que guarde un error de entrada/salida (como "no se eencontró el archivo", "disco lleno", etc)
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;

    // En tests se usa siempre la ruta por defecto (config sin inicializar).
    const DEFAULT_PATH: &str = "data/movements.json";

    /// Mutex global para serializar acceso al archivo de movimientos
    /// (evita que tests en paralelo se interfieran).
    static MOVEMENTS_MUTEX: Mutex<()> = Mutex::new(());

    /// Guarda el contenido original del archivo de movimientos y lo restaura al finalizar.
    fn with_movements_file<F>(test: F)
    where
        F: FnOnce(),
    {
        let _lock = MOVEMENTS_MUTEX.lock().unwrap();
        let path = DEFAULT_PATH;
        let original = fs::read_to_string(path).unwrap_or_default();
        test();
        let _ = fs::write(path, &original);
    }

    #[test]
    fn test_add_and_list_movement() {
        with_movements_file(|| {
            // Iniciar con archivo vacío
            fs::write(DEFAULT_PATH, "[]").unwrap();

            let m = add(
                "2026-12-21".to_string(),
                "Helado".to_string(),
                1, // category_id
                640,
            );

            assert_eq!(m.description, "Helado");
            assert_eq!(m.category_id, 1);
            assert_eq!(m.amount, 640);
            assert_eq!(m.id, 1);

            let list = list_m().unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, 1);
        });
    }

    #[test]
    fn test_add_multiple_movements() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            add("2026-12-21".to_string(), "A".to_string(), 1, 100);
            add("2026-12-22".to_string(), "B".to_string(), 2, 200);

            let list = list_m().unwrap();
            assert_eq!(list.len(), 2);
            assert_eq!(list[0].id, 1);
            assert_eq!(list[1].id, 2);
        });
    }

    #[test]
    fn test_delete_movement() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            add("2026-12-21".to_string(), "A".to_string(), 1, 100);
            add("2026-12-22".to_string(), "B".to_string(), 2, 200);

            let result = delete(1).unwrap();
            assert!(result);

            let list = list_m().unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, 2);
            assert_eq!(list[0].description, "B");
        });
    }

    #[test]
    fn test_delete_nonexistent_movement() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            let result = delete(999).unwrap();
            assert!(!result);
        });
    }

    #[test]
    fn test_edit_movement() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            add("2026-12-21".to_string(), "Original".to_string(), 1, 100);

            let result = edit(
                1,
                Some("2026-12-22".to_string()),
                Some("Modificado".to_string()),
                Some(2),
                Some(999),
            )
            .unwrap();
            assert!(result);

            let list = list_m().unwrap();
            assert_eq!(list[0].date, "2026-12-22");
            assert_eq!(list[0].description, "Modificado");
            assert_eq!(list[0].category_id, 2);
            assert_eq!(list[0].amount, 999);
        });
    }

    #[test]
    fn test_summary_by_month() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            add("2026-12-21".to_string(), "A".to_string(), 1, 100);
            add("2026-12-22".to_string(), "B".to_string(), 2, -50);
            add("2026-11-01".to_string(), "C".to_string(), 1, 300);

            let total_dic = summary(2026, 12).unwrap();
            assert_eq!(total_dic, 50); // 100 + (-50)

            let total_nov = summary(2026, 11).unwrap();
            assert_eq!(total_nov, 300);
        });
    }

    #[test]
    fn test_reindex() {
        with_movements_file(|| {
            fs::write(DEFAULT_PATH, "[]").unwrap();

            add("2026-12-21".to_string(), "A".to_string(), 1, 100);
            add("2026-12-22".to_string(), "B".to_string(), 2, 200);
            delete(1).unwrap(); // queda solo el #2

            let result = reindex().unwrap();
            assert!(result);

            let list = list_m().unwrap();
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, 1); // reindexado a 1
        });
    }
}
