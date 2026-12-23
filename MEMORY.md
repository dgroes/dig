# MEMORY.md — dig

Estado: UI Ratatui completa, formulario corregido, categorías con category_id implementadas.

## Cambios principales
- `src/main.rs`: filtra solo `KeyEventKind::Press` y usa `app.accept_key()`. Vistas de texto (movimientos y categorías) sin cooldown. Carga categorías y asegura "Sin categoría" por defecto. Migra movimientos existentes (category_id=0 → ID de "Sin categoría").
- `src/app.rs`: `NAV_COOLDOWN=80ms`, `INPUT_COOLDOWN=120ms`, `accept_key()`. Vistas: Categories/AddCategory/EditCategory. DeleteTarget::Category. Campos: categories, selected_category, form_category_id, form_category_index. Método `category_name_by_id(id)`.
- `src/tracker.rs`: `Movement.category_id: u64` (reemplaza `category: String`). `add(..., category_id: u64, ...)`, `edit(..., new_category_id: Option<u64>, ...)`. 7 tests con Mutex (todos pasan).
- `src/category.rs`: add, list_m, edit, delete (detecta uso por category_id), delete_with_reassign(id, reassign_to: u64), ensure_default, get_default. Quitado reindex.
- `src/ui/form.rs`: foco con Tab/↑↓ (4 campos + 2 botones, cooldown `puede_navegar`); campo Categoría es desplegable (←→ cicla categorías por ID). input_cursor en BYTES para UTF-8. Enter/Space activan botón GUARDAR/CANCELAR. Guarda form_category_id.
- `src/ui/categories.rs`: listado, añadir, editar, eliminar con advertencia si está en uso y reasignación a "Sin categoría". Formularios de categoría usan Tab/↑↓ (nombre + 2 botones) y Home/End/←→ para el cursor.
- `src/ui/movements.rs`: tecla `c` abre categorías. Muestra nombre de categoría resuelto desde category_id. Encabezado responsivo: empaqueta en filas (grid) `Total`, `Movimientos`, `Presupuesto` (suma budgets del año/mes actual) y `Gastado $X (P%)` (gastos negativos del mes actual); en rojo si supera el presupuesto. La altura de la cabecera se calcula según filas necesarias.
- `src/ui/help.rs`: documentación de teclas de categorías y formularios (incluye navegación con ↑↓).
- `src/ui/confirm_delete.rs`, `src/ui/mod.rs`: manejan DeleteTarget::Category.
- `src/ui/budgets.rs` / `src/budget.rs`: presupuesto sin día (`Budget { year, month, amount }`, `add(year, month, amount)`). Tecla `a` abre `View::AddBudget` (Mes YYYY-MM + Monto, botones GUARDAR/CANCELAR, Tab/↑↓/Ctrl+S/Esc); reutiliza `form_date`, `form_amount`, `form_focus`, `input_cursor`. Valida mes YYYY-MM (añade `-01` para `NaiveDate`) y monto > 0; lista muestra `YYYY-MM`. JSON antiguo con `day` se ignora al leer y se reescribe sin `day` al guardar.
- `src/config.rs`: configuración persistente en `data/config.json` (`dir`, `movements_file`, `budgets_file`, `categories_file`). `config::init()` al arrancar; `config::save()` valida, crea carpeta, limpia comillas y añade `.json` si falta. tracker/budget/category obtienen sus rutas de `config::*_path()`.
- `src/ui/data.rs`: pantalla `View::Data` (tecla `D` en Movimientos): Carpeta + 3 archivos (movimientos, presupuestos, categorías), botones GUARDAR/CANCELAR, Tab/↑↓/←→/Ctrl+S/Esc. Al guardar persiste config, recarga datos (`App::reload_data`) y asegura `Sin categoría` + migración `category_id == 0`.
- `src/app.rs`: `reload_data()` carga las 3 fuentes desde la config activa; `App::new` recibe vectores vacíos y main llama `config::init()` + `reload_data()`.
- `src/ui/widgets.rs`: color de estado rojo si el mensaje contiene `error` o `inválid` (sin distinguir mayúsculas).
- `src/ui/movements.rs`: `D` o `f` abren Datos (footer muestra `f datos` al inicio para terminales estrechos/Termux); reindexar IDs pasa a `R`. Ayuda actualizada.

## Errores a evitar
- Nunca llamar a `category::delete` desde funciones `render_*`: borra la categoría al renderizar. Para comprobar uso, contar `app.movements` por `category_id` (solo lectura). El borrado real va solo en el handler de confirmación.
- `render_header` dibuja título/estado en la fila interior `top()+1`; con cabecera de alto 3 esa es la única fila interior. Para stats/info extra usar cabecera `Length(4)` y dibujar en `top()+2` dentro del borde (nunca encima de la fila del título ni del borde inferior).
- Al cambiar de campo con Tab/↑↓, colocar `input_cursor` al final del campo destino (`len()` en bytes), no en 0 (provocaba inserciones al inicio: "thelado"). Teclas de edición solo deben actuar si el foco está en un campo de texto, no en botones/desplegable.

## Cómo funciona el cooldown
- `accept_key(code)`: rechaza la misma tecla si se presionó hace <120ms.
- `main.rs`: ignora eventos no-Press; vistas de texto sin cooldown; otras vistas usan accept_key antes de handle_input.

- Al capturar texto, permitir `es_caracter_escribible` (vacío, SHIFT, ALT o CONTROL+ALT): en teclado español AltGr llega como CONTROL+ALT y sin esto se perdían `\`, `@`, `|`, etc. (rutas de Windows sin barras).
- El color de estado usa `to_lowercase()` para detectar `Error`/`error` e `inválid`.
- `next_char_boundary` debe avanzar `c.len_utf8()` del carácter en `byte_idx` (antes devolvía el mismo índice y la flecha derecha no movía el cursor).
- Aceptar `KeyEventKind::Press` y `Repeat` (solo ignorar `Release`) para que mantener pulsado Backspace/flechas repita.

## Tests
- `cargo test` -> 7 tests pasan (tracker).
- Los tests usan `data/movements.json` y lo restauran al finalizar.

## Flujo de eliminación de categoría en uso
1. Usuario presiona `d` en categoría con movimientos asociados.
2. Diálogo advierte: "está en uso por N movimiento(es)".
3. `s` = eliminar y reasignar a "Sin categoría"; `n`/`Esc` = cancelar.
4. Los movimientos reasignados cambian su category_id al de "Sin categoría".

## Migración de datos
- Al iniciar, movimientos con `category_id == 0` se les asigna el ID de "Sin categoría" y se guarda el archivo.

## Próximo paso (pendiente)
- El programador podría revisar `summary` en tracker.rs (warning dead_code) y `reindex()` unused Result.