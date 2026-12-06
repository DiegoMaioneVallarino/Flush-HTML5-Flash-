# V03 — Dos claves y exportación PNG

**Estado: procedimiento escrito, ejecución Rust y UI nativa pendientes.**

1. Compilar `cargo build -p flush-engine --features wire --examples`.
2. Ejecutar `cargo test -p flush-export` y `cargo test -p flush-engine --features wire --test dos_claves`.
3. Ejecutar `node scripts/test-animation-native.mjs target/debug/examples/bridge_host.exe target/debug/examples/export_png.exe fixtures/escenas/dos-claves.flush` (Windows; quitar `.exe` en Linux). El archivo fixture solo se crea después de superar el smoke, y nunca se sobreescribe. Si ya existe, omitir el último argumento.
4. Abrir fixture con `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write --project fixtures/escenas/dos-claves.flush` (preferiblemente copia), URL `http://127.0.0.1:5173/?engine=write`. P10: elegir Position y buscar frames 0, 12, 24. La X esperada es 10, 60, 110; Y 20. P12: curva X lineal, Y constante; probar Step, undo y seek. Probar reproducción, pausa, volver a edición y Ctrl+S. Cerrar y reabrir; confirmar que las claves y el recorrido persisten.
5. Exportar desde un documento guardado: `target\debug\examples\export_png.exe prueba.flush salida_png 0 24`. La carpeta debe ser nueva. 25 PNG RGBA8 y marcador COMPLETE. Verificar pixeles al inicio, mitad y final; el smoke automatiza los tres puntos. No hay antialiasing ni paridad visual completa con SVG.

No declarar V03 cerrado sin resultado real de las pruebas, evidencia de UI y gates previos.
