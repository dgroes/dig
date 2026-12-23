use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

const CONFIG_PATH: &str = "data/config.json";

fn default_dir() -> String {
    "data".to_string()
}

fn default_movements_file() -> String {
    "movements.json".to_string()
}

fn default_budgets_file() -> String {
    "budgets.json".to_string()
}

fn default_categories_file() -> String {
    "categories.json".to_string()
}

/// Configuración de origen de datos: carpeta y nombres de los tres ficheros JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataConfig {
    #[serde(default = "default_dir")]
    pub dir: String,
    #[serde(default = "default_movements_file")]
    pub movements_file: String,
    #[serde(default = "default_budgets_file")]
    pub budgets_file: String,
    #[serde(default = "default_categories_file")]
    pub categories_file: String,
}

impl Default for DataConfig {
    fn default() -> Self {
        Self {
            dir: default_dir(),
            movements_file: default_movements_file(),
            budgets_file: default_budgets_file(),
            categories_file: default_categories_file(),
        }
    }
}

impl DataConfig {
    pub fn movements_path(&self) -> PathBuf {
        Path::new(&self.dir).join(&self.movements_file)
    }

    pub fn budgets_path(&self) -> PathBuf {
        Path::new(&self.dir).join(&self.budgets_file)
    }

    pub fn categories_path(&self) -> PathBuf {
        Path::new(&self.dir).join(&self.categories_file)
    }
}

static CONFIG: OnceLock<RwLock<DataConfig>> = OnceLock::new();

fn store() -> &'static RwLock<DataConfig> {
    CONFIG.get_or_init(|| RwLock::new(DataConfig::default()))
}

/// Carga `data/config.json` si existe; si no, usa las rutas por defecto.
/// Debe llamarse una vez al iniciar la aplicación.
pub fn init() -> DataConfig {
    let cfg = fs::read_to_string(CONFIG_PATH)
        .ok()
        .and_then(|texto| serde_json::from_str::<DataConfig>(&texto).ok())
        .unwrap_or_default();

    if let Ok(mut guard) = store().write() {
        *guard = cfg.clone();
    }
    cfg
}

/// Devuelve una copia de la configuración activa.
pub fn current() -> DataConfig {
    store()
        .read()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

/// Limpia comillas envolventes y espacios (útil al pegar rutas de Windows).
fn clean_path(value: &str) -> String {
    let trimmed = value.trim();
    let unquoted = if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    unquoted.trim().to_string()
}

/// Normaliza el nombre de un archivo de datos: añade ".json" si falta.
fn normalize_file(value: &str) -> String {
    let name = clean_path(value);
    if name.to_lowercase().ends_with(".json") {
        name
    } else {
        format!("{name}.json")
    }
}

/// Valida, guarda la configuración en disco y la activa en memoria.
/// También crea la carpeta de datos si no existe.
pub fn save(mut cfg: DataConfig) -> io::Result<()> {
    cfg.dir = clean_path(&cfg.dir);
    cfg.movements_file = normalize_file(&cfg.movements_file);
    cfg.budgets_file = normalize_file(&cfg.budgets_file);
    cfg.categories_file = normalize_file(&cfg.categories_file);

    if cfg.dir.is_empty()
        || cfg.movements_file == ".json"
        || cfg.budgets_file == ".json"
        || cfg.categories_file == ".json"
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "La carpeta y los nombres de archivo no pueden estar vacíos",
        ));
    }

    let parent = Path::new(CONFIG_PATH).parent();
    if let Some(parent) = parent {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let data_dir = Path::new(&cfg.dir);
    if !data_dir.as_os_str().is_empty() {
        fs::create_dir_all(data_dir)?;
    }

    let json = serde_json::to_string_pretty(&cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    fs::write(CONFIG_PATH, json)?;

    if let Ok(mut guard) = store().write() {
        *guard = cfg;
    }
    Ok(())
}

pub fn movements_path() -> String {
    current().movements_path().to_string_lossy().to_string()
}

pub fn budgets_path() -> String {
    current().budgets_path().to_string_lossy().to_string()
}

pub fn categories_path() -> String {
    current().categories_path().to_string_lossy().to_string()
}
