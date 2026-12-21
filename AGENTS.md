# AGENTS.md — dig
Programa CLI de terminal para la gestión de ingresos y egresos monetarios personales.
## Stack y estructura
- Rust como backend
- Ratatui (Rust) para la interfaz
## Convenciones
- El código deberá estar en ingles, pero los comentarios y mensajes UI en español
- Patrones que hay que seguir (y cuál es el archivo de referencia).
## Datos
dig trabaja con JSON como su data inicial. Dentro de ese formato se encontrará los movimientos de gastos, categorías y presupuestos. La clave es conectar esa data con IDs.
## Forma de trabajar
- La parte de funciones propias de Rust serán realizadas por el programador, las partes que involucran la UI (Ratatui) serán hechas por el agente. Cuando por errores o mejoras que debe tener la parte del programador el agente deberá avisar el problema.
## Límites
- ✅ Siempre: lo que debe hacer sin preguntar.
- ✅ Siempre: actualizar `MEMORY.md` al terminar cada tarea. 
- ⚠️ Pregunta antes: crear archivos nuevos, cambiar el formato de los datos guardados.
- 🚫Nunca: añadir dependencias, frameworks o un paso de build. 
## Memoria
- Al empezar, lee `MEMORY.md` para conocer el estado del proyecto y las decisiones
tomadas.
- Al terminar una tarea, actualízalo: estado actual, decisiones importantes (con su
porqué) y errores a evitar.
- Mantenlo breve (máximo ~50 líneas): resume o elimina lo que ya no aporte.
- Si algo se convierte en una regla permanente, propón moverlo a `AGENTS.md` en lugar de
dejarlo en la memoria.
- No guardes nunca datos sensibles (claves, tokens, datos personales). 
