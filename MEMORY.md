# MEMORY.md — dig

Estado: UI Ratatui terminada y compilando. Backend (Rust + JSON) ya existía.

## Cambios realizados
- `src/main.rs`: bucle TUI usando `app::App` y `ui::{render, handle_input}`; quitado `render_splash` directo (ahora es una vista más).
- `src/app.rs`: modelo de estado `App` con `View` (Splash, Movements, AddMovement, EditMovement, Budgets, Summary, Help), formulario, desplazamiento de lista, splash con temporizador, `NAV_COOLDOWN` (120ms), `ACTION_COOLDOWN` (200ms), `last_nav` y `last_action`.
- `src/ui/` (separado de ui.rs en módulos ordenados):
  - `mod.rs`: punto de entrada, `render` y `handle_input` despachan a cada vista.
  - `widgets.rs`: colores, `render_header`, `render_footer`, `render_splash`, `puede_navegar`, `puede_accionar`.
  - `movements.rs`: pantalla de lista de movimientos.
  - `form.rs`: formulario añadir/editar movimiento.
  - `budgets.rs`: pantalla de presupuestos.
  - `summary.rs`: resumen mensual.
  - `help.rs`: pantalla de ayuda.
- Datos movidos de la raíz a `data/`: `movements.json` y `budgets.json`.
- `src/tracker.rs` y `src/budget.rs`: `DEFAULT_PATH` apuntan a `data/movements.json` y `data/budgets.json`.

## Corrección: sensibilidad del teclado
- Se aplicó `ACTION_COOLDOWN = 200ms` a todas las teclas de cambio de vista/acción (b, s, h, q, a, e, d, Esc) en todas las pantallas.
- Se aplicó `NAV_COOLDOWN = 120ms` a las flechas ↑↓ en movimientos y presupuestos.
- Esto evita que un toque abra y cierre pantallas de inmediato por repetición automática del teclado del SO.

## Reglas y convenciones (AGENTS.md)
- Código en inglés; comentarios y mensajes UI en español.
- El agente hace la UI (Ratatui); el programador hace funciones propias de Rust (backend).
- Nunca añadir dependencias, frameworks ni pasos de build.
- Preguntar antes de cambiar formato de datos guardados.

## Próximo paso (pendiente)
- El programador podría revisar/usar `summary` en tracker.rs (warning dead_code) si quiere mostrarlo en la UI de resumen.
