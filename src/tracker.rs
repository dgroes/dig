use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, ErrorKind};

use crate::storage::{load_movements, save_movements};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Movement {
    pub id: u64,
    pub date: String,
    pub description: String,
    pub category: String,
    pub amount: i64,
}

pub fn next_id() -> u64 {
    // 1. Si no existe o falla al leer, usa "[]" por defecto
    let contenido = fs::read_to_string("movements.json").unwrap_or_else(|_| "[]".to_string());

    // 2. Si el JSON está vacío o inválido, usa un Vec vacío por defecto
    let movements: Vec<Movement> = serde_json::from_str(&contenido).unwrap_or_default();

    // Calcular el siguiente ID (maximo ID actual + 1)
    movements.iter().map(|m| m.id).max().unwrap_or(0) + 1
}

pub fn add(date: String, description: String, category: String, amount: i64) -> Movement {
    let movement = Movement {
        id: next_id(),
        date,
        description,
        category,
        amount,
    };

    let mut movements = load_movements().unwrap_or_default();

    movements.push(movement.clone());

    save_movements(&movements);
    movement
}

pub fn list_m() -> Result<Vec<Movement>, io::Error> {
    load_movements()
}

pub fn summary(year: i32, month: u32) -> Result<i64, io::Error> {
    let movements = load_movements()?;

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
    let mut movements = load_movements()?;
    let len_before = movements.len();

    movements.retain(|m| m.id != id);

    let deleted = movements.len() < len_before;
    if deleted {
        save_movements(&movements);
    }

    Ok(deleted)
}

/* pub fn edit(
    id: u64,
    new_date: Option<String>,
    new_desc: Option<String>,
    new_amount: Option<i64>,
) -> Result<bool, io: Error> {
    print()
}
 */