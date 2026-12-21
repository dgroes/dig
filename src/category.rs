use chrono::{Local};
use serde::{Deserialize, Serialize};
use std::io::{self};
use crate::storage::{load_document, save_document};
use crate::utils::{HasId, next_id};

const DEFAULT_PATH: &str = "data/categories.json";
const DEFAULT_CATEGORY_NAME: &str = "Sin categoría";
const MOVEMENTS_PATH: &str = "data/movements.json";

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
    category
}

/// Asegura que exista la categoría por defecto "Sin categoría".
/// Devuelve la categoría por defecto (creándola si no existe).
pub fn ensure_default() -> Result<Category, io::Error> {
    let mut categories: Vec<Category> = load_document(DEFAULT_PATH)?;
    if let Some(cat) = categories.iter().find(|c| c.name == DEFAULT_CATEGORY_NAME) {
        return Ok(cat.clone());
    }

    let category = Category {
        id: next_id::<Category>(DEFAULT_PATH),
        name: DEFAULT_CATEGORY_NAME.to_string(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    categories.push(category.clone());
    save_document(DEFAULT_PATH, &categories);
    Ok(category)
}

/// Devuelve la categoría por defecto "Sin categoría" (la crea si no existe).
pub fn get_default() -> Result<Category, io::Error> {
    ensure_default()
}

pub fn list_m() -> Result<Vec<Category>, io::Error> {
    load_document(DEFAULT_PATH)
}

pub fn edit(id: u64, new_name: String) -> Result<bool, io::Error> {
    let mut categories: Vec<Category> = load_document(DEFAULT_PATH)?;
    let mut result = false;
    for c in &mut categories {
        if c.id == id {
            result = true;
            c.name = new_name;
            break;
        }
    }
    if result {
        save_document(DEFAULT_PATH, &categories);
    }
    Ok(result)
}

/// Resultado de intentar eliminar una categoría.
pub enum DeleteResult {
    /// Se eliminó correctamente.
    Deleted,
    /// La categoría está en uso por `count` movimientos.
    InUse { count: usize },
    /// La categoría no existe.
    NotFound,
}

/// Elimina una categoría por su ID.
/// Si la categoría está en uso, devuelve `DeleteResult::InUse` con la cantidad
/// de movimientos que la usan (no la elimina).
pub fn delete(id: u64) -> Result<DeleteResult, io::Error> {
    let mut categories: Vec<Category> = load_document(DEFAULT_PATH)?;
    let category_name = match categories.iter().find(|c| c.id == id) {
        Some(c) => c.name.clone(),
        None => return Ok(DeleteResult::NotFound),
    };

    // Verificar si la categoría está en uso en movimientos.
    let movements: Vec<crate::tracker::Movement> = load_document(MOVEMENTS_PATH)?;
    let in_use_count = movements.iter().filter(|m| m.category == category_name).count();

    if in_use_count > 0 {
        return Ok(DeleteResult::InUse { count: in_use_count });
    }

    categories.retain(|c| c.id != id);
    save_document(DEFAULT_PATH, &categories);
    Ok(DeleteResult::Deleted)
}

/// Elimina una categoría y reasigna todos los movimientos que la usaban
/// a otra categoría (por defecto "Sin categoría").
pub fn delete_with_reassign(id: u64, reassign_to: &str) -> Result<bool, io::Error> {
    let mut categories: Vec<Category> = load_document(DEFAULT_PATH)?;
    let category_name = match categories.iter().find(|c| c.id == id) {
        Some(c) => c.name.clone(),
        None => return Ok(false),
    };

    // Reasignar movimientos que usaban esta categoría.
    let mut movements: Vec<crate::tracker::Movement> = load_document(MOVEMENTS_PATH)?;
    for m in &mut movements {
        if m.category == category_name {
            m.category = reassign_to.to_string();
        }
    }
    save_document(MOVEMENTS_PATH, &movements);

    // Eliminar la categoría.
    categories.retain(|c| c.id != id);
    save_document(DEFAULT_PATH, &categories);
    Ok(true)
}
