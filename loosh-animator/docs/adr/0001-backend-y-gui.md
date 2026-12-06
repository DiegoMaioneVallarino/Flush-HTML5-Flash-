# ADR-0001 · Backend y GUI
Estado: propuesta / decisión bloqueada hasta evidencia A01. Hito v0.0.11 entrega laboratorio; v0.0.12 cierra si se cumplen criterios.

Candidatos: egui/wgpu, Slint/FemtoVG, Tauri React (WebView del SO, Canvas2D/WebGPU) y Electron React (Chromium, Canvas2D/WebGPU). Los dos web comparten exactamente el workload; los nativos comparten función de generación Rust. No se presupone que el resultado de un navegador sea el del contenedor real. FemtoVG no representa una implementación wgpu nativa dedicada; si resulta necesario se añadirá un spike de integración explícito antes de aceptar.

La decisión debe evaluar rendimiento presentado, memoria, latencia, compatibilidad, entrada de tableta/IME, integración con motor Rust, distribución y coste de mantener fallback. Ver `benchmarks/lab/protocolo.md`. `resultados.csv` empieza sin mediciones. No hay ganador. En caso de fallo WebGPU, Canvas2D es fallback experimental del laboratorio, no decisión de renderer final. El editor offline permanece independiente.

La producción requiere lockfiles, pruebas reproducibles, PNG de referencia, política de color y memoria, y aprobación humana. Reversión: no migrar el editor ni generar contratos de transporte específicos hasta aceptar ADR.

## v0.0.12 · Evidencia y decisión provisional
Se incorpora `flush-render` con un plan independiente del backend y un renderer CPU headless para rectángulos opacos. Es una referencia de corrección, **no una elección del backend interactivo**. La imagen de referencia se generó con Node y se verificó con comparación de píxeles; falta compilar Rust y contrastar su salida. No hay mediciones de hardware, ni lockfile Cargo, ni validación de contenedores. No se incorpora `shaders/geometry/solid.wgsl` de producción, ruta condicionada a elección WGSL. El laboratorio conserva sus candidatos experimentales. A01 sigue abierto hasta evidencia y aprobación. Se puede avanzar en contratos independientes del backend sin comprometer GUI/GPU; no marcar el hito como aprobado.
