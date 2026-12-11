use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct Movement {
    pub id: u32,
    pub date: String,
    pub description: String,
    pub category: String,
    pub amount: i64,
}

pub fn next_id() -> u32 {
    // 1. Si no existe o falla al leer, usa "[]" por defecto
    let contenido = fs::read_to_string("movements.json").unwrap_or_else(|_| "[]".to_string());

    // 2. Si el JSON está vacío o inválido, usa un Vec vacío por defecto
    let movements: Vec<Movement> = serde_json::from_str(&contenido).unwrap_or_default();

    // Calcular el siguiente ID (maximo ID actual + 1)
    movements.iter().map(|m| m.id).max().unwrap_or(0) + 1
}

pub fn add(date: String, description: String, category: String, amount: i64) -> Movement {
    Movement {
        id: next_id(),
        date,
        description,
        category,
        amount,
    }
}
