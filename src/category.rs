use chrono::{Local};
use serde::{Deserialize, Serialize};
use std::io::{self};
use crate::config;
use crate::storage::{load_document, save_document};
use crate::utils::{HasId, next_id};

const DEFAULT_CATEGORY_NAME: &str = "Sin categoría";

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
    let path = config::categories_path();
    let category = Category {
        id: next_id::<Category>(&path),
        name,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let mut categories = load_document(&path).unwrap_or_default();
    categories.push(category.clone());
    save_document(&path, &categories);
    category
}

/// Asegura que exista la categoría por defecto "Sin categoría".
/// Devuelve la categoría por defecto (creándola si no existe).
pub fn ensure_default() -> Result<Category, io::Error> {
    let path = config::categories_path();
    let mut categories: Vec<Category> = load_document(&path)?;
    if let Some(cat) = categories.iter().find(|c| c.name == DEFAULT_CATEGORY_NAME) {
        return Ok(cat.clone());
    }

    let category = Category {
        id: next_id::<Category>(&path),
        name: DEFAULT_CATEGORY_NAME.to_string(),
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    categories.push(category.clone());
    save_document(&path, &categories);
    Ok(category)
}

/// Devuelve la categoría por defecto "Sin categoría" (la crea si no existe).
pub fn get_default() -> Result<Category, io::Error> {
    ensure_default()
}

pub fn list_m() -> Result<Vec<Category>, io::Error> {
    load_document(&config::categories_path())
}

pub fn edit(id: u64, new_name: String) -> Result<bool, io::Error> {
    let path = config::categories_path();
    let mut categories: Vec<Category> = load_document(&path)?;
    let mut result = false;
    for c in &mut categories {
        if c.id == id {
            result = true;
            c.name = new_name;
            break;
        }
    }
    if result {
        save_document(&path, &categories);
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
    let cat_path = config::categories_path();
    let mov_path = config::movements_path();
    let mut categories: Vec<Category> = load_document(&cat_path)?;
    let category_exists = categories.iter().any(|c| c.id == id);
    if !category_exists {
        return Ok(DeleteResult::NotFound);
    }

    // Verificar si la categoría está en uso en movimientos (por category_id).
    let movements: Vec<crate::tracker::Movement> = load_document(&mov_path)?;
    let in_use_count = movements.iter().filter(|m| m.category_id == id).count();

    if in_use_count > 0 {
        return Ok(DeleteResult::InUse { count: in_use_count });
    }

    categories.retain(|c| c.id != id);
    save_document(&cat_path, &categories);
    Ok(DeleteResult::Deleted)
}

/// Elimina una categoría y reasigna todos los movimientos que la usaban
/// a otra categoría (por defecto "Sin categoría").
pub fn delete_with_reassign(id: u64, reassign_to: u64) -> Result<bool, io::Error> {
    let cat_path = config::categories_path();
    let mov_path = config::movements_path();
    let mut categories: Vec<Category> = load_document(&cat_path)?;
    let category_exists = categories.iter().any(|c| c.id == id);
    if !category_exists {
        return Ok(false);
    }

    // Reasignar movimientos que usaban esta categoría (por category_id).
    let mut movements: Vec<crate::tracker::Movement> = load_document(&mov_path)?;
    for m in &mut movements {
        if m.category_id == id {
            m.category_id = reassign_to;
        }
    }
    save_document(&mov_path, &movements);

    // Eliminar la categoría.
    categories.retain(|c| c.id != id);
    save_document(&cat_path, &categories);
    Ok(true)
}
