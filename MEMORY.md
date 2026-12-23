# MEMORY.md — dig

Estado: UI Ratatui completa, formulario corregido, categorías con category_id implementadas.

## Cambios principales
- `src/main.rs`: filtra solo `KeyEventKind::Press` y usa `app.accept_key()`. Carga categorías y asegura "Sin categoría" por defecto. Migra movimientos existentes (category_id=0 → ID de "Sin categoría").
- `src/app.rs`: `NAV_COOLDOWN=80ms`, `INPUT_COOLDOWN=120ms`, `accept_key()`. Vistas: Categories/AddCategory/EditCategory. DeleteTarget::Category. Campos: categories, selected_category, form_category_id, form_category_index. Método `category_name_by_id(id)`.
- `src/tracker.rs`: `Movement.category_id: u64` (reemplaza `category: String`). `add(..., category_id: u64, ...)`, `edit(..., new_category_id: Option<u64>, ...)`. 7 tests con Mutex (todos pasan).
- `src/category.rs`: add, list_m, edit, delete (detecta uso por category_id), delete_with_reassign(id, reassign_to: u64), ensure_default, get_default. Quitado reindex.
- `src/ui/form.rs`: campo Categoría es desplegable (↑↓ cicla categorías por ID). input_cursor en BYTES para UTF-8. Enter/Space activan botón GUARDAR/CANCELAR. Guarda form_category_id.
- `src/ui/categories.rs`: listado, añadir, editar, eliminar con advertencia si está en uso y reasignación a "Sin categoría".
- `src/ui/movements.rs`: tecla `c` abre categorías. Muestra nombre de categoría resuelto desde category_id.
- `src/ui/help.rs`: documentación de teclas de categorías y formulario.
- `src/ui/confirm_delete.rs`, `src/ui/mod.rs`: manejan DeleteTarget::Category.

## Cómo funciona el cooldown
- `accept_key(code)`: rechaza la misma tecla si se presionó hace <120ms.
- `main.rs`: ignora eventos no-Press; vistas de texto sin cooldown; otras vistas usan accept_key antes de handle_input.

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