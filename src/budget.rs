use std::io;

use crate::storage::{load_document, save_document};
use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::utils::{HasId, next_id};

const DEFAULT_PATH: &str = "data/budgets.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    pub id: u64,
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub amount: i64,
    pub created_at: String,
}

impl HasId for Budget {
    fn id(&self) -> u64 {
        self.id
    }
}

pub fn add(year: u32, month: u32, day: u32, amount: i64) -> Budget {
    let budget = Budget {
        id: next_id::<Budget>(DEFAULT_PATH),
        year,
        month,
        day,
        amount,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    let mut budgets: Vec<Budget> = load_document(DEFAULT_PATH).unwrap_or_default();

    budgets.push(budget.clone());

    save_document(DEFAULT_PATH, &budgets);
    budget
}

pub fn list_m() -> Result<Vec<Budget>, io::Error> {
    load_document(DEFAULT_PATH)
}

pub fn delete(id: u64) -> Result<bool, io::Error> {
    let mut budgets: Vec<Budget> = load_document(DEFAULT_PATH)?;
    let len_before = budgets.len();

    budgets.retain(|b| b.id != id);

    let deleted = budgets.len() < len_before;
    if deleted {
        save_document(DEFAULT_PATH, &budgets);
    }
    Ok(deleted)
}
