use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::io::{self};

use crate::storage::{load_document, save_document};
use crate::utils::{HasId, next_id};

const DEFAULT_PATH: &str = "data/movements.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movement {
    pub id: u64,
    pub date: String,
    pub description: String,
    pub category: String,
    pub amount: i64,
    pub created_at: String,
}

impl HasId for Movement {
    fn id(&self) -> u64 {
        self.id
    }
}

pub fn add(date: String, description: String, category: String, amount: i64) -> Movement {
    let movement = Movement {
        id: next_id::<Movement>(DEFAULT_PATH),
        date,
        description,
        category,
        amount,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let mut movements = load_document(DEFAULT_PATH).unwrap_or_default();

    movements.push(movement.clone());

    save_document(DEFAULT_PATH, &movements);
    movement
}

pub fn list_m() -> Result<Vec<Movement>, io::Error> {
    load_document(DEFAULT_PATH)
}

pub fn summary(year: i32, month: u32) -> Result<i64, io::Error> {
    let movements: Vec<Movement> = load_document(DEFAULT_PATH)?;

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
    let mut movements: Vec<Movement> = load_document(DEFAULT_PATH)?;
    let len_before = movements.len();

    movements.retain(|m| m.id != id);

    let deleted = movements.len() < len_before;
    if deleted {
        save_document(DEFAULT_PATH, &movements);
    }

    Ok(deleted)
}

pub fn edit(
    id: u64,
    new_date: Option<String>,
    new_desc: Option<String>,
    new_category: Option<String>,
    new_amount: Option<i64>,
) -> Result<bool, io::Error> {
    // El "?" al final, es para desempaquetar un Result
    let mut movements: Vec<Movement> = load_document(DEFAULT_PATH)?;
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
            if let Some(category) = new_category {
                m.category = category;
            }
            if let Some(amount) = new_amount {
                m.amount = amount;
            }
            break;
        }
    }

    if result {
        save_document(DEFAULT_PATH, &movements);
    }
    Ok(result)
}

pub fn reindex() -> Result<bool, io::Error> {
    let mut movements: Vec<Movement> = load_document(DEFAULT_PATH)?;
    let mut counter = 1;

    for m in &mut movements {
        m.id = counter;
        counter += 1;
    }

    save_document(DEFAULT_PATH, &movements);
    // OK(true): Compartimento de éxito, que guarda un bool
    // Err(io::Error) el compartimento de fallo, que guarde un error de entrada/salida (como "no se eencontró el archivo", "disco lleno", etc)
    Ok(true)
}
