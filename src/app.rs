use std::time::{Duration, Instant};

use crate::budget::Budget;
use crate::tracker::Movement;

/// Tiempo mínimo entre navegaciones consecutivas (evita el "doble salto" por repetición del teclado).
pub const NAV_COOLDOWN: Duration = Duration::from_millis(80);
/// Tiempo mínimo entre acciones de cambio de vista (evita abrir/cerrar pantallas de inmediato).
pub const ACTION_COOLDOWN: Duration = Duration::from_millis(100);

/// Pantalla actual de la aplicación (interfaz de usuario).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Splash,
    Movements,
    AddMovement,
    EditMovement,
    Budgets,
    Summary,
    Help,
    /// Diálogo emergente de confirmación de eliminación.
    ConfirmDelete,
}

/// Objeto pendiente de eliminación tras confirmación del usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteTarget {
    Movement(u64),
    Budget(u64),
}

/// Modelo de estado de la interfaz de usuario (TUI).
/// Toda la información que necesita la pantalla vive aquí.
pub struct App {
    pub movements: Vec<Movement>,
    pub budgets: Vec<Budget>,
    pub selected: usize,
    pub view: View,
    pub status: String,
    // Formulario de movimiento (añadir / editar)
    pub form_date: String,
    pub form_desc: String,
    pub form_category: String,
    pub form_amount: String,
    pub form_focus: usize, // 0=fecha, 1=descripción, 2=categoría, 3=monto
    pub input_value: String,
    pub input_cursor: usize,
    pub editing_id: Option<u64>,
    // Desplazamiento de la lista de movimientos
    pub list_scroll: u16,
    // Control del splash
    pub splash_start: Option<Instant>,
    // Última navegación ↑↓ (para cooldown y evitar saltos dobles)
    pub last_nav: Option<Instant>,
    // Última acción de cambio de vista (para evitar abrir/cerrar de inmediato)
    pub last_action: Option<Instant>,
    // Objeto pendiente de eliminación (diálogo de confirmación)
    pub delete_confirm: Option<DeleteTarget>,
    pub should_quit: bool,
}

impl App {
    pub fn new(movements: Vec<Movement>, budgets: Vec<Budget>) -> Self {
        Self {
            movements,
            budgets,
            selected: 0,
            view: View::Splash,
            status: String::new(),
            form_date: String::new(),
            form_desc: String::new(),
            form_category: String::new(),
            form_amount: String::new(),
            form_focus: 0,
            input_value: String::new(),
            input_cursor: 0,
            editing_id: None,
            list_scroll: 0,
            splash_start: Some(Instant::now()),
            last_nav: None,
            last_action: None,
            delete_confirm: None,
            should_quit: false,
        }
    }

    pub fn selected_movement(&self) -> Option<&Movement> {
        self.movements.get(self.selected)
    }
}
