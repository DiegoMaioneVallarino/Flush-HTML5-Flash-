# A01 · Protocolo de comparación · v0.0.11
Estado: preparado, sin decisión tecnológica. A00 conserva ADR propuestas.

## Entrada y condiciones
`fixtures/lab/escena-base.json` v1 es la única configuración. Escena opaca 960×540, orden de dibujo ascendente, rectángulos sin stroke, cinco colores sRGB. Para índice i, ancho=8+i%35, alto=8+(7i)%29, t=frame%240 (0 estático); x=(73i+t(1+i%3))%(960-ancho); y=(47i+t(1+i%2))%(540-alto). Se repite cada 240 actualizaciones. El movimiento es por actualización, no por reloj; no equivale todavía a reproducción temporal real.

- Ejecutar cada candidato en ventana de 1100×760 o mayor con escena completa visible, escala OS 100%, mismo monitor y frecuencia (ideal 60 Hz), sin otros procesos pesados, misma alimentación y configuración de energía. Registrar CPU/GPU/RAM, sistema, controlador, versión del host, renderer y escalado/DPR. Hardware inicial de referencia: i5-3470 / GTX 1050 (equipo objetivo, no medido aquí).
- Cargas: 100, 1000, 10000 objetos, estático y animado. Cada combinación en cada ruta disponible: egui/wgpu, Slint/FemtoVG, Tauri Canvas2D/WebGPU y Electron Canvas2D/WebGPU. Ejecutar 3 repeticiones, reiniciar el host entre series; no comparar resultados con escena recortada, ventanas minimizadas ni software GPU no identificado.
- 120 callbacks de calentamiento y 300 de medida. No interactuar con la ventana durante la serie. Descartar una serie interrumpida y registrar motivo. El temporizador nativo solicita 60 Hz; el navegador usa requestAnimationFrame, cuya frecuencia depende del monitor. No equiparar intervalo de callback a fotograma efectivamente presentado.
- Guardar JSON de cada corrida (web: botón exportar; nativo: línea FLUSH_LAB en terminal). Añadir filas en resultados.csv con metadatos y p50/p95/p99. No copiar valores de ejemplo. Guardar stdout o JSON original en una carpeta local de resultados (ignorada por Git). Las mediciones de software deben marcarse como tales.

## Métricas y límites
| Métrica | Método en v0.0.11 | Estado |
|---|---|---|
| callback_interval_ms | Intervalo monotónico entre callbacks, nearest-rank p50/p95/p99 | Instrumentada; no FPS presentado |
| cpu_submit_ms | CPU: generación + envío de formas (egui painter, Slint model, Canvas2D draw, WebGPU queue submit) | Instrumentada; alcances diferentes, no GPU ni CPU total |
| Presentación real / GPU | Timestamp GPU si disponible y trazas de presentación con herramienta del SO | Pendiente |
| Latencia física entrada→píxel | Cámara de alta velocidad o equipo especializado, registrar p50/p95 y método | Pendiente |
| RAM/VRAM | Administrador de tareas o profiler, incluir procesos hijos, pico y estado estable | Manual |
| Arranque | Desde lanzar proceso hasta primera escena visible, 5 repeticiones frías y calientes | Manual |
| Tamaño | Artefacto release + dependencias de distribución, no node_modules de desarrollo | Pendiente |
| Texto/IME y tableta | Escribir, seleccionar, pegar, probar acentos y composición IME; registrar presión/tilt si expuestos y limitaciones | Manual; web muestra datos Pointer Events, nativo no mide presión |
| Integración | Anotar permisos, puente, coste de distribución, GPU ausente/contexto perdido, complejidad | Manual |

Los percentiles de CPU/intervalo no sustituyen la prueba de latencia ni el presupuesto de 16.67 ms. No sumar ni dividir métricas de distinta naturaleza. Las rutas web exportan un PNG de Canvas2D estático como evidencia de fixture, no captura del backend WebGPU. Nativos: captura manual de la escena, sin exportador headless en esta versión. El PNG revisado y backend headless pertenecen a v0.0.12.

## Criterio de salida A01
Repeticiones documentadas, compatibilidad y fallback probados en las plataformas objetivo, escena de referencia revisada, integración de entrada validada, riesgos de memoria y licencias registrados. ADR-0001 solo pasa a aceptada tras revisión humana de evidencia. Si una ruta no compila o no tiene GPU, registrar blocked/unsupported con el error, no asignarle tiempo cero. La v0.0.11 entrega el laboratorio; A01 no está cerrado.

## v0.0.12 · Referencia gráfica
Baseline `tests/referencia/escena-base.png`: 1000 rectángulos estáticos, frame 0. Generado por Node sin dependencias; no es salida GPU ni Rust. `npm run test:render` verifica igualdad de RGBA8 decodificado. Para comparar un render Rust: `cargo run -p flush-render --example headless -- fixtures/lab/escena-base.json target/escena-base.png 1000 0 static` y `node scripts/render-reference.mjs --compare target/escena-base.png`. Usar salida nueva; no sobrescribir el baseline. El criterio para este subconjunto es cero píxeles diferentes. `python scripts/verificar.py --native` ejecuta tres comparaciones y pruebas Rust si están instaladas las herramientas. Los benchmarks interactivos y revisión humana siguen pendientes; este control no otorga puntos de rendimiento ni selecciona backend.
