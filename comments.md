# C01: Serde
Framework estándar en Rust para seerializar (converrir estructuras de datos de Rust a formatos como JSON, YAML, TOML o binario) y desserializar (hacer el cambio inverso) de forma rápida y genérica.

## Cómo funciona
- **Separa el modelo del formato**: Tus `struct` o `enum` no dependen de un formato concreto. Serde actúa como puente con librerías específicas de formato (como `serde_json` o `toml`).
- **Generación en tiempo de compilación**: En vez de usar reflexión en tiempo de ejecución, usa los rasgos (`traits`) `Serialize` y `Deserialize` y macros como `#[derive(Serialize, Deserialize)]` para generar el código sin sobrecarga extra
- **Atributos de control**: Permite renombrar campos, omitir valores o aplanar estructuras al convertir datos de APIs o archivos externos

Ejemplo con JSON:
```toml
# Cargo.toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rs
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Usuario {
    nombre: String,
    activo: bool,
}

fn main() {
    let u = Usuario {
        nombre: "Ana".to_string(),
        activo: true,
    };

    let json = serde_json::to_string(&u).unwrap();
    println!("{json}"); // {"nombre":"Ana","activo":true}
}

```
## C02: Render Splash
Primero están las importaciones:
- `use ratatui::Frame`: Es el lienzo de un fotograma. Representa la terminal en ese instante y tiene el método para dibujar widgets.
- `use ratatui::layout::{Alignment, Constraint, Layout}` Herramientas para dividir la pantalla en rectángulos y alinear texto
- `use ratatui::widgets::{Block, Borders, Paragraph}`; (Ratatui) — Widgets listos para dibujar;