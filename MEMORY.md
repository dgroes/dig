# MEMORY.md — dig

Estado: UI Ratatui completa, formulario corregido (cursor UTF-8), tests unitarios.

## Cambios principales
- `src/main.rs`: filtra solo `KeyEventKind::Press` y usa `app.accept_key()` para
  bloquear teclas duplicadas rápidas. En vistas de texto (formulario) se escribe
  libremente sin cooldown.
- `src/app.rs`: `NAV_COOLDOWN=80ms`, `INPUT_COOLDOWN=120ms`, `accept_key()`.
- `src/ui/` (módulos): mod.rs, widgets.rs, movements.rs, form.rs, budgets.rs,
  summary.rs, help.rs, confirm_delete.rs. Diálogo de confirmación al eliminar
  (s/n).
- `src/ui/form.rs`: ESCRIBE DIRECTAMENTE en los campos según el foco.
  `input_cursor` almacena offset en BYTES (no caracteres) para que
  `String::insert/remove` funcionen con UTF-8 (ñ, á, é, etc.). Helper functions:
  `char_to_byte_offset`, `prev_char_boundary`, `next_char_boundary`.
- `src/tracker.rs`: 7 tests unitarios (add, list, delete, edit, summary,
  reindex) con `Mutex` para serializar acceso al archivo JSON.

## Cómo funciona el cooldown (src/app.rs, src/main.rs)
- `accept_key(code)`: rechaza la misma tecla si se presionó hace <120ms.
- `main.rs`: ignora eventos no-Press; en vistas de texto no aplica cooldown;
  en otras vistas llama `accept_key` antes de `handle_input`.

## Tests
- `cargo test` -> 7 tests pasan (tracker).
- Los tests usan `data/movements.json` y lo restauran al finalizar.

## Corregido en esta sesión
- Bug: al escribir en el campo Categoría (o cualquier campo con caracteres
  multibyte como "ñ"), el programa hacía panic por `is_char_boundary`.
  Causa: `input_cursor` contaba caracteres pero `String::insert/remove`
  esperan índices en bytes. Fix: usar byte offsets en todo el manejo del
  cursor.
- Bug: al presionar Enter/Space con el foco en el botón GUARDAR o CANCELAR,
  no pasaba nada. Fix: Enter y Space ahora activan el botón en foco.

## Próximo paso (pendiente)
- El programador podría revisar `summary` en tracker.rs (warning dead_code).
