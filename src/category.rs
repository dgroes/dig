use chrono::{Local};
use serde::{Deserialize, Serialize};
use std::io::{self};
use crate::storage::{load_document, save_document};
use crate::utils::{HasId, next_id};

const DEFAULT_PATH: &str = "data/categories.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub created_at: String,
}

impl HasId for Category {
    fn id(&self) -> u64 {
        self.id
    }
}

pub fn add(name: String) -> Category {
    let category = Category {
        id: next_id::<Category>(DEFAULT_PATH),
        name,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let mut categories = load_document(DEFAULT_PATH).unwrap_or_default();

    categories.push(category.clone());

    save_document(DEFAULT_PATH, &categories);
    reindex();
    category
}

pub fn list_m() -> Result<Vec<Category>, io::Error> {
    load_document(DEFAULT_PATH)
}

pub fn reindex() -> Result<bool, io::Error> {
    let mut categories: Vec<Category> = load_document(DEFAULT_PATH)?;
    let mut counter = 1;

    for m in &mut categories {
        m.id = counter;
        counter += 1;
    }

    save_document(DEFAULT_PATH, &categories);
    // OK(true): Compartimento de éxito, que guarda un bool
    // Err(io::Error) el compartimento de fallo, que guarde un error de entrada/salida (como "no se eencontró el archivo", "disco lleno", etc)
    Ok(true)
}
