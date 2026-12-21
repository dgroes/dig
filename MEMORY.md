# MEMORY.md — dig

Estado: UI Ratatui completa, formulario corregido, categorías implementadas.

## Cambios principales
- `src/main.rs`: filtra solo `KeyEventKind::Press` y usa `app.accept_key()` para
  bloquear teclas duplicadas rápidas. Carga categorías y asegura "Sin categoría"
  por defecto al iniciar.
- `src/app.rs`: `NAV_COOLDOWN=80ms`, `INPUT_COOLDOWN=120ms`, `accept_key()`.
  Nuevas vistas: Categories, AddCategory, EditCategory. Nuevo DeleteTarget::Category.
  Campos: categories, selected_category, form_category_index, form_category_name.
- `src/category.rs`: add, list_m, edit, delete (detecta uso en movimientos),
  delete_with_reassign (reasigna a "Sin categoría"), ensure_default, get_default.
  Quitado reindex.
- `src/ui/` (módulos): mod.rs, widgets.rs, movements.rs, form.rs, budgets.rs,
  summary.rs, help.rs, confirm_delete.rs, categories.rs (nuevo).
- `src/ui/form.rs`: campo Categoría es ahora un desplegable (↑↓ cicla categorías).
  input_cursor en BYTES para UTF-8. Enter/Space activan botón GUARDAR/CANCELAR.
- `src/ui/categories.rs`: listado, añadir, editar, eliminar con advertencia si
  la categoría está en uso y reasignación a "Sin categoría".
- `src/ui/movements.rs`: tecla `c` abre categorías.
- `src/ui/help.rs`: documentación de teclas de categorías y formulario.
- `src/tracker.rs`: 7 tests unitarios con Mutex (todos pasan).

## Cómo funciona el cooldown
- `accept_key(code)`: rechaza la misma tecla si se presionó hace <120ms.
- `main.rs`: ignora eventos no-Press; vistas de texto sin cooldown; otras vistas
  usan accept_key antes de handle_input.

## Tests
- `cargo test` -> 7 tests pasan (tracker).
- Los tests usan `data/movements.json` y lo restauran al finalizar.

## Flujo de eliminación de categoría en uso
1. Usuario presiona `d` en categoría con movimientos asociados.
2. Diálogo advierte: "está en uso por N movimiento(es)".
3. `s` = eliminar y reasignar a "Sin categoría"; `n`/`Esc` = cancelar.
4. Los movimientos reasignados cambian su categoría a "Sin categoría".

## Próximo paso (pendiente)
- El programador podría revisar `summary` en tracker.rs (warning dead_code).
- `data/categories.json` se crea automáticamente al iniciar.