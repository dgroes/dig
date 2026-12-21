# MEMORY.md — dig

Estado: UI Ratatui completa, formulario corregido, tests unitarios agregados.

## Cambios principales
- `src/main.rs`: filtra solo `KeyEventKind::Press` y usa `app.accept_key()` para
  bloquear teclas duplicadas rápidas. En vistas de texto (formulario) se escribe
  libremente sin cooldown.
- `src/app.rs`: `NAV_COOLDOWN=80ms`, `INPUT_COOLDOWN=120ms`, `accept_key()`.
  Quitado `ACTION_COOLDOWN` y `last_action`.
- `src/ui/` (módulos): mod.rs, widgets.rs, movements.rs, form.rs, budgets.rs,
  summary.rs, help.rs, confirm_delete.rs. Diálogo de confirmación al eliminar
  (s/n).
- `src/ui/form.rs`: ESCRIBE DIRECTAMENTE en los campos (form_date, form_desc,
  form_category, form_amount) según el foco, sin buffer `input_value` separado.
  Esto corrige que al presionar Ctrl+S los campos no guardados quedaran vacíos.
- `src/tracker.rs`: 7 tests unitarios (add, list, delete, edit, summary,
  reindex) con `Mutex` para serializar acceso al archivo JSON.

## Cómo funciona el cooldown (src/app.rs, src/main.rs)
- `accept_key(code)`: rechaza la misma tecla si se presionó hace <120ms.
- `main.rs`: ignora eventos no-Press; en vistas de texto no aplica cooldown;
  en otras vistas llama `accept_key` antes de `handle_input`.

## Tests
- `cargo test` -> 7 tests pasan (tracker).
- Los tests usan `data/movements.json` y lo restauran al finalizar.

## Próximo paso (pendiente)
- El programador podría revisar `summary` en tracker.rs (warning dead_code).
