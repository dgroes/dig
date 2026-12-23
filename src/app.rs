use std::time::{Duration, Instant};

use crate::budget::Budget;
use crate::category::Category;
use crate::tracker::Movement;

pub const NAV_COOLDOWN: Duration = Duration::from_millis(80);
pub const INPUT_COOLDOWN: Duration = Duration::from_millis(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Splash,
    Movements,
    AddMovement,
    EditMovement,
    Categories,
    AddCategory,
    EditCategory,
    Budgets,
    AddBudget,
    Data,
    Summary,
    Help,
    ConfirmDelete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteTarget {
    Movement(u64),
    Budget(u64),
    Category(u64),
}

pub struct App {
    pub movements: Vec<Movement>,
    pub budgets: Vec<Budget>,
    pub categories: Vec<Category>,
    pub selected: usize,
    pub selected_category: usize,
    pub view: View,
    pub status: String,
    pub form_date: String,
    pub form_desc: String,
    pub form_category: String,
    pub form_category_id: u64,
    pub form_category_index: usize,
    pub form_category_name: String,
    pub form_amount: String,
    pub data_dir: String,
    pub data_movements_file: String,
    pub data_budgets_file: String,
    pub data_categories_file: String,
    pub form_focus: usize,
    pub input_value: String,
    pub input_cursor: usize,
    pub editing_id: Option<u64>,
    pub editing_category_id: Option<u64>,
    pub list_scroll: u16,
    pub help_scroll: u16,
    pub splash_start: Option<Instant>,
    pub last_nav: Option<Instant>,
    pub last_key_code: Option<crossterm::event::KeyCode>,
    pub last_key_at: Option<Instant>,
    pub delete_confirm: Option<DeleteTarget>,
    pub should_quit: bool,
}

impl App {
    pub fn new(
        movements: Vec<Movement>,
        budgets: Vec<Budget>,
        categories: Vec<Category>,
    ) -> Self {
        Self {
            movements,
            budgets,
            categories,
            selected: 0,
            selected_category: 0,
            view: View::Splash,
            status: String::new(),
            form_date: String::new(),
            form_desc: String::new(),
            form_category: String::new(),
            form_category_id: 0,
            form_category_index: 0,
            form_category_name: String::new(),
            form_amount: String::new(),
            data_dir: String::new(),
            data_movements_file: String::new(),
            data_budgets_file: String::new(),
            data_categories_file: String::new(),
            form_focus: 0,
            input_value: String::new(),
            input_cursor: 0,
            editing_id: None,
            editing_category_id: None,
            list_scroll: 0,
            splash_start: Some(Instant::now()),
            last_nav: None,
            last_key_code: None,
            last_key_at: None,
            delete_confirm: None,
            should_quit: false,
            help_scroll: 0,
        }
    }

    /// Carga movimientos, presupuestos y categorías desde las rutas configuradas.
    /// Asegura la categoría por defecto y migra category_id == 0.
    pub fn reload_data(&mut self) -> std::io::Result<()> {
        crate::category::ensure_default()?;
        self.categories = crate::category::list_m()?;
        self.movements = crate::tracker::list_m()?;
        self.budgets = crate::budget::list_m()?;

        let default_id = self
            .categories
            .iter()
            .find(|c| c.name == "Sin categoría")
            .map(|c| c.id)
            .unwrap_or(0);

        let mut migrated = false;
        for m in &mut self.movements {
            if m.category_id == 0 {
                m.category_id = default_id;
                migrated = true;
            }
        }
        if migrated {
            crate::storage::save_document(&crate::config::movements_path(), &self.movements);
        }

        self.selected = 0;
        self.selected_category = 0;
        self.list_scroll = 0;
        Ok(())
    }

    pub fn selected_movement(&self) -> Option<&Movement> {
        self.movements.get(self.selected)
    }

    pub fn selected_category(&self) -> Option<&Category> {
        self.categories.get(self.selected_category)
    }

    /// Resuelve el nombre de una categoría por su ID.
    /// Devuelve "Sin categoría" si no se encuentra.
    pub fn category_name_by_id(&self, category_id: u64) -> String {
        self.categories
            .iter()
            .find(|c| c.id == category_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Sin categoría".to_string())
    }

    pub fn accept_key(&mut self, code: crossterm::event::KeyCode) -> bool {
        let now = Instant::now();
        let is_dup = self.last_key_code == Some(code)
            && self
                .last_key_at
                .is_some_and(|t| now.duration_since(t) < INPUT_COOLDOWN);

        if is_dup {
            return false;
        }

        self.last_key_code = Some(code);
        self.last_key_at = Some(now);
        true
    }
}
