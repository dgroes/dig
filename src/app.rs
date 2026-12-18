use crate::budget::Budget;
use crate::tracker::Movement;

pub struct App {
    pub movements: Vec<Movement>,
    pub budgets: Vec<Budget>,
    pub selected: usize,
    pub status: String,
    pub should_quit: bool,
}
