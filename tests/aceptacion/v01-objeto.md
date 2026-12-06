# V01 — Crear, mover, deshacer y reabrir un rectángulo

Estado: prueba de integración escrita en v0.0.24, ejecución Rust y aceptación interactiva pendientes. No equivale al cierre de V01.

## Automático

Desde la raíz: `python scripts/validate-native.py`. La etapa 04 ejecuta `engine/crates/flush-engine/tests/objeto.rs` con wire y comprueba creación, movimiento, undo/redo, ZIP, fingerprint, identidad y geometría al reabrir. Las etapas 07 y 08 comprueban el protocolo del host y persistencia con documentos temporales. La prueba no usa archivos personales.

## Manual (Windows)

1. Ejecutar el validador y obtener el binario `bridge_host.exe` de la carpeta de informe, solo si pasó la etapa 05. Detener cualquier servidor anterior. Arrancar desde raíz: `npm run dev -- --engine "RUTA_DEL_HOST" --engine-write --new-project prueba-v01.flush` (usar un nombre inexistente).
2. Abrir `http://127.0.0.1:5173/?engine=write`. Seleccionar T14, dibujar un rectángulo. Confirmar P03 y P24, y seleccionar con V. P01 debe mostrar dimensiones y posición de la entidad.
3. Arrastrar una vez, observar cambio de posición; Ctrl+Z restaura el estado anterior y Ctrl+Y el movimiento. Confirmar que el historial tiene una única transacción por gesto. Escape durante arrastre cancela sin crear revisión.
4. Ctrl+S: esperar confirmación de guardado. Detener el host y reiniciar con `--project prueba-v01.flush` en lugar de `--new-project`. La geometría, posición e identidad deben conservarse; historial de sesión reiniciado. No probar sobre archivos importantes.
5. Anotar versión, entorno, resultado, capturas y errores. No marcar V01 como aceptado si falla alguno de los criterios ni si faltan operaciones exigidas por la especificación original (selector, capas, propiedades, etc.).
