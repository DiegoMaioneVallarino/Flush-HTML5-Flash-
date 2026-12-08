DOCUMENTO MAESTRO  /  REVISIÓN 39

# Loosh Animator — Documento maestro de avance

Registro acumulativo de desarrollo · v0.0.1 a v0.0.52

Corte: 6 de diciembre de 2026. Proyecto anteriormente denominado FLUSH. Este documento complementa la especificación y el inventario de 337 rutas; no los sustituye.

### Estado en este corte

| Indicador | Resultado | Interpretación |
| --- | --- | --- |
| Entregas del plan de 20 | 20/20 (100 %) | v0.0.4–v0.0.23; no es avance total del producto. |
| Rutas del inventario presentes | 185/337 (54.90 %) | Presencia de archivo, no implementación completa. |
| Pruebas en Windows (v0.0.14) | 83/83 | 49 Node + 34 Rust; modo --core. |
| Pruebas de entrega v0.0.15 | 51/51 Node | 12 nuevas pruebas Rust escritas; no ejecutadas. |
| Pruebas de entrega v0.0.16 | 58/58 Node | 5 nuevas pruebas Rust escritas; wire nativo pendiente. |
| Pruebas de entrega v0.0.17 | 63/63 Node | 5 pruebas Rust nuevas escritas; smoke nativo y gestos en navegador pendientes. |
| Pruebas de entrega v0.0.18 | 70/70 Node | Chromium aislado con proyección simulada; Rust/wire pendientes. |
| Pruebas de entrega v0.0.19 | 73/73 Node | Seis pruebas Rust escritas y smoke de persistencia pendientes. |
| Pruebas de entrega v0.0.20 | 76/76 Node | Cuatro nuevas pruebas Rust y smoke de jerarquía escritos, no ejecutados. |
| Pruebas de entrega v0.0.21 | 82/82 Node | Cuatro pruebas Rust adicionales y smoke wire escritos; no ejecutados. |
| Pruebas de entrega v0.0.22 | 87/87 Node | 10 pruebas Rust de núcleo y 1 JSON escritas, no ejecutadas; smoke temporal pendiente. |
| Pruebas de entrega v0.0.23 | 92/92 Node | 4 nuevas pruebas Rust escritas; smoke PNG y UI nativa pendientes. |
| Pruebas de entrega v0.0.24 | 92/92 Node + 4/4 Python | Rust bloqueado por ausencia del compilador en el entorno; etapas dependientes omitidas. |
| Pruebas de entrega v0.0.25 | 94/94 Node + 4/4 Python | Diez pruebas Rust de paths escritas, no ejecutadas. |
| Pruebas de entrega v0.0.26 | 96/96 Node + 4/4 Python | Doce pruebas Rust nuevas de Bézier escritas; no ejecutadas. |
| Pruebas de entrega v0.0.27 | 101/101 Node + 4/4 Python | Tres pruebas Rust nuevas y smoke de reapertura escritos; no ejecutados. |
| Pruebas de entrega v0.0.28 | 107/107 Node + 4/4 Python | Tres pruebas Rust nuevas y smoke ampliado escritos; no ejecutados. |
| Pruebas de entrega v0.0.29 | 113/113 Node + 4/4 Python | Seis pruebas Rust nuevas y smoke ampliado escritos, no ejecutados. |
| Pruebas de entrega v0.0.30 | 122/122 Node + 4/4 Python | Nueve nuevas pruebas, dos de manejadores con viewport simulado; smoke nativo ampliado no ejecutado. |
| Pruebas de entrega v0.0.31 | 124/124 Node + 4/4 Python | Dos comprobaciones estructurales nuevas; 14 pruebas Rust de contactos escritas, no ejecutadas. |
| Pruebas de entrega v0.0.32 | 126/126 Node + 4/4 Python | Dos comprobaciones estructurales nuevas; 13 pruebas Rust de regiones escritas, no ejecutadas. |
| Pruebas de entrega v0.0.33 | 128/128 Node + 4/4 Python | Dos comprobaciones estructurales nuevas; 12 pruebas Rust de booleanas escritas, no ejecutadas. |
| Pruebas de entrega v0.0.34 | 134/134 Node + 4/4 Python | Seis nuevas pruebas Node; cuatro pruebas Rust de relleno escritas, no ejecutadas. |
| Pruebas de entrega v0.0.35 | 140/140 Node + 4/4 Python | Seis nuevas pruebas Node; cuatro pruebas Rust de corte escritas, no ejecutadas. |
| Pruebas de entrega v0.0.36 | 146/146 Node + 4/4 Python | Seis nuevas pruebas Node; cuatro pruebas Rust de borrado escritas, no ejecutadas. |
| Pruebas de entrega v0.0.37 | 153/153 Node + 4/4 Python | Siete nuevas pruebas de línea, snapping y gestos simulados; Rust y navegador pendientes. |
| Pruebas de entrega v0.0.38 | 160/160 Node + 4/4 Python | Siete pruebas T22; smoke nativo ampliado, no ejecutado. |
| Pruebas de entrega v0.0.39 | 167/167 Node + 4/4 Python | Siete pruebas T23; dos pruebas Rust escritas y no ejecutadas. |
| Pruebas de entrega v0.0.40 | 174/174 Node + 4/4 Python | Siete nuevas pruebas T21; cuatro pruebas Rust escritas y no ejecutadas. |
| Pruebas de entrega v0.0.41 | 183/183 Node + 4/4 Python | Nueve pruebas T20: muestreo y transferencia de propiedades, viewport y P02 simulados; sin pruebas nativas nuevas. |
| Pruebas de entrega v0.0.42 | 190/190 Node + 4/4 Python | Siete pruebas P07; color y herramientas, panel opcional; sin pruebas Rust nuevas. |
| Pruebas de entrega v0.0.43 | 197/197 Node + 4/4 Python | Siete pruebas P08; presets, JSON, P02 y miniaturas; sin pruebas Rust nuevas. |
| Pruebas de entrega v0.0.44 | 203/203 Node + 4/4 Python | Seis pruebas P04; cinco pruebas Rust escritas, no ejecutadas; integración documental pendiente. |
| Pruebas de entrega v0.0.45 | 210/210 Node + 4/4 Python | Siete pruebas T17; cinco Rust escritas sin ejecutar; texto documental pendiente. |
| Pruebas de entrega v0.0.46 | 213/213 Node + 4/4 Python | Tres comprobaciones estructurales SVG; diez pruebas Rust escritas sin ejecutar. |
| Pruebas de entrega v0.0.47 | 215/215 Node + 4/4 Python | Dos comprobaciones estructurales; siete pruebas Rust nuevas escritas sin ejecutar. |
| Pruebas de entrega v0.0.48 | 217/217 Node + 4/4 Python | Dos comprobaciones estructurales; seis pruebas Rust escritas, no ejecutadas; V04 abierto. |
| Pruebas de entrega v0.0.49 | 219/219 Node + 4/4 Python | Dos comprobaciones estructurales; ocho pruebas Rust escritas, no ejecutadas. |
| Pruebas de entrega v0.0.50 | 221/221 Node + 4/4 Python | Dos comprobaciones estructurales; ocho pruebas Rust escritas, no ejecutadas. |
| Pruebas de entrega v0.0.51 | 223/223 Node + 4/4 Python | Dos comprobaciones estructurales; nueve pruebas Rust escritas, no ejecutadas. |
| Pruebas de entrega v0.0.52 | 231/231 Node + 4/4 Python | Ocho pruebas P11; navegador local bloqueado; sin Rust nuevo. |
| Historial Git comprobado (ZIP v0.0.14) | 8 commits | Después, 25 entregas numeradas hasta v0.0.39; 33 commits estimados en ese corte; 43 tras v0.0.49 y 44 tras v0.0.50 y 45 tras v0.0.51 y 46 tras v0.0.52 si se confirmó uno por entrega. Recuento actual requiere git rev-list --count HEAD. |
| Backend de producción | Sin decidir | A01 abierto; no hay benchmarks reales. |

### Objetivo del producto

Editor de animación 2D gratuito y de alto rendimiento, inspirado en Adobe Animate y Toon Boom Harmony. Busca integrar dibujo vectorial y tradicional, animación temporal, símbolos, rigging, composición, producción y runtime. La interfaz actual es un prototipo de interacción; el núcleo Rust empieza a constituir la fuente de verdad del documento.

Figura 1. Interfaz v0.0.9, base visual conservada durante las primeras iteraciones del motor. Captura de la entrega histórica, no del motor integrado.


---

## 01  /  Historial de interfaz

Primera etapa: diseñar y probar la interacción antes de conectar el modelo de documento. Los mockups se conservan como referencia de UX, no como lógica productiva.

### v0.0.1 · Editor Lab offline

Servidor Node local, TypeScript embebido, React 16 y ReactDOM locales. Demostración temporal de rectángulos/elipses, selección, arrastre, inspector, eliminación, zoom/pan y timeline ilustrativa.

Alcance / pendiente: Ese prototipo de dibujo no equivale al renderer ni a geometría Rust; la v0.0.2 lo reemplazó por un lienzo vacío. Sin HMR, persistencia ni GPU.

### v0.0.2 · UI Foundation

Identidad visual oscura con amarillo, superficies luminosas, paneles y barras, herramientas registradas, P01 propiedades, P05 biblioteca, P10 timeline inicial; layout limitado al viewport.

Alcance / pendiente: Datos de muestra. No hay documento real; React offline provisional.

### v0.0.3 · V01 UI

Diez menús, pestañas de documentos de muestra, P02 opciones por herramienta, P24 historial simulado, barra de estado. P01 amplía transformación, apariencia y fuentes de propiedad.

Alcance / pendiente: Archivo/guardar/undo/redo son acciones de demostración.

### v0.0.4 · Dock Management

Tres separadores redimensionables, teclado y arrastre, plegado/restauración, cierre, reapertura, reordenación de pestañas y modo enfoque. Distribución guardada en localStorage.

Alcance / pendiente: Sin docks flotantes ni intercambio de pestañas entre regiones. 5 pruebas UI en esta entrega.

### v0.0.5 · Scenes & Diagnostics

P06: crear, duplicar, renombrar, ordenar, seleccionar y eliminar escenas; dimensiones, FPS, duración. ProjectDialog con presets y validación. P26: gráficas, percentiles y logs de demostración.

Alcance / pendiente: Escenas por documento en memoria; métricas de CPU/GPU, RAM y latencia simuladas, VRAM no disponible. 8 pruebas UI.


---

## 02  /  Interacción avanzada

### v0.0.6 · Outliner & Hierarchy

P03: capas/grupos/objetos, selección múltiple, búsqueda, renombrado, menú contextual, visibilidad, bloqueo heredado, solo, reordenar y cambiar padre; breadcrumb y navegación anidada. Rechazo de ciclos y movimientos inválidos.

Alcance / pendiente: Árbol de muestra por escena; no modifica transformaciones globales ni historial real. 13 pruebas UI.

### v0.0.7 · Navigator & Alignment

P25: zoom 10–400 %, paneo, rotación, miniatura, encuadre, reglas, cuadrícula y guías. Vista compartida con viewport y P02. P09: alineación/distribución, referencias de selección, escena y objeto clave; snapping de guías.

Alcance / pendiente: 100 % es encuadre inicial, no escala física. Alineación sobre tres objetos de muestra; snapping de objetos pendiente. 18 pruebas UI.

### v0.0.8 · Timeline & Graph Editor

P10: tracks desplegables, playhead, claves, rangos, reproducción, loop, zoom temporal y bloques de hasta 120 frames. P12: edición de valores/tiempo, curvas lineal/step/Bézier y tangentes. Estado de muestra compartido por escena.

Alcance / pendiente: No anima el canvas ni guarda claves. Auto-key y onion skin son indicadores; P11 sigue placeholder. 22 pruebas UI.

### v0.0.9 · Workspace & Interaction Foundation

Seis espacios: Dibujo, Animación, Rig, Composición, Escena y Scripting; layouts independientes persistentes, escala/densidad, foco contextual, atajos y menú contextual del viewport. Migración de preferencias antiguas a Animación.

Alcance / pendiente: Sin reasignación individual de teclas ni dispatch real. 26 pruebas UI. Cierre del alcance visual de esta fase.

### Paneles presentes en la entrega actual

P01 Propiedades · P02 Opciones · P03 Jerarquía · P05 Biblioteca · P06 Escenas · P09 Alineación · P10 Timeline · P12 Curvas · P24 Historial · P25 Navegador · P26 Diagnóstico. P05 es una presentación inicial; los 11 archivos no representan 11 paneles productivos terminados. P11 no tiene archivo propio aún.


---

## 03  /  Arquitectura y laboratorio

### v0.0.10 · Architecture Contracts (A00)

19 rutas A00 presentes. Catálogo de 255 IDs en 20 familias; entradas, clases D/S/V/P/J/A, permisos, historial, handler previsto y aceptación. Modelo de documento, identidad, propiedades, coordenadas, tiempo, selección y flujos. Once ADR propuestas.

Alcance / pendiente: Ningún handler Rust de comandos. 57 payloads con tipos avanzados diferidos; otros 198 propuestos. Aprobación técnica, legal/licencia y backend pendientes.

### v0.0.11 · Technology Lab (A01)

Cuatro candidatos aislados: egui/wgpu, Slint/FemtoVG, Tauri/React y Electron/React. Fixture determinista 960 × 540, 100/1,000/10,000 rectángulos, estático/animado, 120 warmup + 300 muestras, tres repeticiones previstas. Instrumentación de intervalos y preparación/envío CPU, p50/p95/p99; Canvas2D/WebGPU experimental.

Alcance / pendiente: Sin compilación ni ejecución acreditada de hosts de escritorio, WebGPU o benchmarks reales. resultados.csv solo tiene encabezado. No confundir intervalo de callbacks con latencia física o tiempo GPU.

### v0.0.12 · Render Foundation (A01 parcial)

flush-render: plan de rectángulos opacos ordenados, validación, clipping, CPU RGBA8 y PNG headless sRGB. Límites provisionales de 16,777,216 píxeles, 64 MiB de buffer, 100,000 rectángulos y 134,217,728 píxeles de pintura acumulada. Referencia independiente Node y comparación de píxeles. Siete ADR adicionales y ADR-0001 actualizada.

Alcance / pendiente: 5 pruebas Node de referencia superadas; falta compilar renderer Rust y comparar sus PNG. Sin curvas, alfa, antialiasing ni GPU productiva.

### Decisiones y evidencias

Hay 19 archivos ADR en el paquete: 11 de A00 y 8 vinculados a A01 (incluida ADR-0001). Su redacción no certifica aprobación. El renderer CPU es una referencia de corrección, no una elección de backend. El shader productivo y Cargo.lock están ausentes.


---

## 04  /  Núcleo Rust

### v0.0.13 · Types & Math Engine

flush-types: 19 identificadores tipados de 128 bits, EntityAddress/PropertyAddress, rutas de instancia y 15 esquemas iniciales de propiedades (transform, rectangle, appearance y bounds). Fuentes de propiedades representadas, no evaluadas. flush-math: vectores y matrices f64, traslación, rotación, escala, sesgado, inversión, composición, AABB, coordenadas, DPR, zoom anclado, reparent matemático y preservación de pivote.

Alcance / pendiente: Validación nativa Windows: 6 pruebas de tipos y 14 de matemáticas. Incluye matrices singulares, 512 transformaciones deterministas y anidación. Sin evaluación de tracks ni integración con UI.

### v0.0.14 · Document Engine

flush-document: Project, Composition, Layer, Entity y componentes Transform/Appearance; IDs monotónicos por proyecto, FPS y duración racionales, orden explícito, jerarquías, validación de referencias y ciclos, bloqueo heredado, extensiones opacas y snapshots. flush-assets: registro de recursos, identidad y distinción entre recurso faltante y no disponible.

Alcance / pendiente: Validación nativa Windows: 11 pruebas documento y 3 recursos. Serialización JSON experimental con feature snapshot-json aún pendiente de test; no es el formato .flush. Sin dispatcher, historial real, geometría, bridge, animación ni guardado productivo.

### v0.0.15 · Command Engine

Diez rutas V01 nuevas: `flush-commands/Cargo.toml`, `src/{lib,dispatch,transaction,history,doc,edt,trf,app}.rs` y `tests/undo.rs`. Dispatcher Rust síncrono con propietario único, envelope tipado (`request_id`, proyecto, revisión esperada y comando), control de contexto y permisos del host. Operaciones documentales DOC-008, TRF-001, APP-001/002/005/006; DOC-009 validación no mutante; EDT-001/002/010 navegación reversible. Batch interno, copia de trabajo temporal para atomicidad, parches tipados antes/después de propiedades y ajustes, historial de 128 entradas y máximo 1024 parches por transacción. Undo/redo conservan identidad y orden, revisión monotónica, rechazo de revisiones obsoletas, descarte de redo al editar tras undo. Preview desconectada, cancelar al descartarla; 20 muestras deben confirmar una sola entrada. Traslación en escena/padre/local y exclusión de doble traslado de descendientes seleccionados. Señales de invalidación, no caches reales. Actualización de `configure_scene`, verificador, catálogo, ADR-0004, versión npm y rótulos Loosh.

Alcance / pendiente: 51 comprobaciones Node ejecutadas con éxito; 12 pruebas Rust nuevas escritas (sin compilador en entorno de entrega). La evidencia Windows de v0.0.14 permanece histórica. No hay parches estructurales de crear/eliminar, historial persistente, protocolo IPC, deduplicación de solicitudes, resolución de instancias ni conexión con UI; los APP se limitan al dominio Object y Paint/Stroke/Blend disponibles en el núcleo. La copia temporal del proyecto no se considera solución de rendimiento validada; se medirá y optimizará. El catálogo conserva estado de aceptación planned; añade metadatos runtime al subconjunto. V01 y A01 siguen abiertos.

### v0.0.16 · Engine Bridge

Nueve rutas V01 nuevas: `flush-engine/{Cargo.toml,src/lib.rs,src/session.rs,src/query.rs}`, `packages/contracts/{package.json,src/generated.ts}`, `packages/engine-bridge/{package.json,src/index.ts}` y `docs/api/commands.md`. La sesión posee el dispatcher y serializa mutaciones mediante acceso exclusivo. Las consultas de resumen, capas, entidades, inspector e historial devuelven proyecciones de la revisión confirmada; capas/entidades paginadas (256 máximo), orden por ID con índices de hermanos y padres explícitos. Eventos de cambios confirmados (128 revisiones retenidas), detección de hueco y petición de resincronización. Permisos del host; rechazo de sesión incorrecta, revisión obsoleta, error de transporte y consultas inválidas. IDs hex de 128 bits y revisiones u64 decimales viajan como cadenas.

Archivos auxiliares: `flush-engine/src/wire.rs`, `examples/bridge_host.rs`, `scripts/{generate-contracts,test-bridge,test-bridge-native,bridge-process}.mjs`. Wire JSON experimental sobre stdin/stdout, host con fixture desechable; expone los diez comandos tipados de v0.0.15, no Batch ni previews. Declaración TS mantenida en Rust y extraída por generador; no es reflexión serde automática. Cliente TS con una petición en vuelo, correlación, comprobación de revisión, reconexión explícita, sin reintentos automáticos de escritura. El servidor HTTP optativo es solo lectura, loopback, mismo origen, con límite de tamaño/timeout. `?engine=1` consulta la revisión real de la fixture y muestra su estado en la barra existente; los paneles y lienzo siguen siendo mockups. Sin flag, el servidor sigue arrancando offline. No se ha seleccionado transporte definitivo.

Alcance / pendiente: 58 pruebas Node ejecutadas (51 previas + 7 nuevas), incluida prueba del transporte con doble Node y frontera HTTP; 5 pruebas Rust nuevas escritas y smoke test nativo sin ejecutar. No hay compilador Rust en el entorno de entrega, no hay evidencia de regresión Rust de v0.0.15 ni de JSON/renderer. No se realizó typecheck integral ni prueba visual Chromium en esta entrega. Aún no se conectan ediciones reales a los paneles, no hay render de entidades ni persistencia. Ver `docs/api/commands.md` para pruebas Windows y conexión opcional.

### v0.0.17 · First Geometry

Cinco rutas nuevas del inventario V01: `engine/crates/flush-geometry/{Cargo.toml,src/lib.rs,src/primitives.rs}`, `engine/crates/flush-commands/src/vec.rs` y `apps/editor/src/tools/T14-rectangle.ts`. `Rectangle` guarda ancho, alto y cuatro radios locales; valida finitud y dimensiones positivas, reduce proporcionalmente radios que solapan y genera un contorno SVG de arcos. Componente nativo opcional en `ComponentMap`; compatibilidad de lectura de snapshots previos mediante default serde, sin validar todavía JSON. Propiedades width, height y radii admitidas por el documento; no existe aún un comando de edición individual de esas tres propiedades. VEC-003 crea exclusivamente rectángulos raíz en una capa de dibujo raíz, visible y no bloqueada. Inserción estructural con entidad e índice; undo retira la entidad, redo restaura ID/orden exactos; el contador de IDs no retrocede. Transacción atómica y señales de invalidación existentes. Máximo inicial de 2048 rectángulos por composición para este modo de prueba. No se incorpora borrado general ni reparenting.

Sexta consulta `geometry` retorna contornos, matriz afín y apariencia confirmados por Rust en orden de capas y objetos raíz. No evalúa grupos, símbolos, timeline, blending avanzado ni geometría distinta de rectángulos. El modo optativo `--engine-write` y `?engine=write` conecta T14 al host local desechable: arrastre en cuatro direcciones, Shift o proporción para cuadrados, radio uniforme desde P02, activar relleno y trazo (colores de prueba fijos), preview local no persistente, envío único al soltar, cancelación con Escape. Parches de creación, undo/redo a través del menú/atajos globales y refresco de proyección tras respuesta; no hay mutación optimista. El endpoint de desarrollo limita escrituras a VEC-003 y EDT-001/002; conserva acceso por loopback, mismo origen, tamaños y timeout. Por defecto sigue solo lectura o sin motor. Se utiliza una sola composición de fixture compartida por el lienzo; pestañas, jerarquía, inspector, timeline e historial visual siguen siendo mockups; selección y movimiento reales quedan para v0.0.18. SVG provisional no es flush-render productivo. No se abre ni guarda ningún archivo real.

Alcance / pendiente: 63 pruebas Node ejecutadas (5 nuevas); cinco pruebas Rust escritas (2 primitiva, 2 transacción, 1 proyección). Se amplió smoke test de bridge nativo para crear/undo/redo y verificar proyección exacta. Rust no disponible en el entorno de entrega; no se han ejecutado pruebas nativas, JSON, ni prueba de gestos en Chromium. No se afirma que el flujo V01 haya superado aceptación. Backend gráfico y benchmark A01 abiertos.

### v0.0.18 · Selection & Movement

Nueva ruta V01: `apps/editor/src/tools/T01-selection.ts`. Se amplían `Viewport.tsx`, `App.tsx`, `Workspace.tsx`, P01, P02, P03 y P24, así como `flush-engine/src/{query,wire}.rs`, los contratos generados y el bridge local. T01 selecciona por clic en orden inverso de pintura, usando la inversa de la matriz afín, arcos de esquina normalizados para relleno y `isPointInStroke` SVG para contorno. Excluye objetos bloqueados, ocultos y sin pintura visible. Admite Ctrl/Cmd/Shift + clic (alternar), Ctrl/Cmd+A y Escape con foco en el lienzo, y marquee (intersección de AABB geométricos en coordenadas de escena, no píxeles exactos). P02 modo Área y multiselección conectados. Selección de sesión UI, no mutación documental ni handler SEL Rust; `sel.rs` queda pendiente. Las cajas y sus esquinas son indicadores, no manipuladores de escala todavía.

El arrastre de la selección usa preview local sin modificar Rust; al soltar se envía un único TRF-001 con todos los targets y la revisión esperada. Escape restaura la selección previa y cancela la previsualización; revisiones obsoletas o desconexiones no se reintentan automáticamente. El traslado es en coordenadas de escena y pasa por la transacción reversible existente. La consulta geometry añade nombre, capa, bloqueo, dimensiones, radios efectivos y posición local. Se requiere recompilar bridge_host; el cliente detecta filas antiguas. En modo nativo P01 muestra datos confirmados de solo lectura (incluidos valores mixtos), P03 lista por capa los rectángulos visibles y permite seleccionar, P24 muestra transacciones reales y ejecuta undo/redo también desde los botones superiores. La UI offline conserva mocks. El host solo admite escrituras VEC-003, TRF-001 y EDT-001/002 cuando se activa explícitamente --engine-write. Las demás operaciones y seguridad del endpoint se conservan.

Límites: raíz de una fixture efímera, no anidación, no reparenting, no edición directa de propiedades, no snapping de objetos, no selección persistente ni guardado. Las pestañas y otros paneles siguen siendo de muestra; SVG provisional. La conexión nativa aún requiere compilación/validación del host. A01 y V01 no cerrados.

### Mapa de responsabilidades

| Crate / ruta bajo engine/crates | Responsabilidad | Estado |
| --- | --- | --- |
| flush-types / ids.rs, properties.rs | Identidad y esquemas de datos | Rust 6/6 |
| flush-math / transform.rs, bounds.rs | Álgebra afín y límites | Rust 14/14 |
| flush-assets / registry.rs | Referencias y disponibilidad | Rust 3/3 |
| flush-document / project.rs, entity.rs | Modelo documental autoritativo | Rust 11/11; JSON pendiente |
| flush-commands / dispatch.rs, transaction.rs, history.rs | Comandos, transacciones y navegación reversible | Código; pruebas Rust pendientes |
| flush-engine / session.rs, query.rs | Sesión, proyecciones, eventos versionados | Código; Rust y wire pendientes |
| flush-geometry / primitives.rs | Primitiva de rectángulo paramétrica, radios y contorno | Código; pruebas Rust pendientes |
| flush-render / plan.rs, headless.rs | Render CPU de referencia | Código; Rust pendiente |

Flujo objetivo (fixture optativa con creación/undo/redo desde el lienzo, pendiente de validación nativa): interacción React → bridge → comandos/transacciones → documento Rust → plan de render → renderer → proyecciones UI. No trasladar la fixture de React al modelo de producción.


---

## 05  /  Validación e inventario

Evidencia: salida CMD proporcionada por el desarrollador el 27/11/2026, ejecutando python scripts/verificar.py --core en Loosh Animator. Rustup instaló 1.90.0 (toolchain fijada), sobre Windows x86_64 MSVC. Python 3.12.2. No es una nueva ejecución del asistente.

| Suite | Superadas | Qué demuestra |
| --- | --- | --- |
| UI | 26/26 | Regresiones de interacción/estado de muestra |
| Contratos | 13/13 | Integridad del inventario y catálogo; chequeos estáticos |
| Lab | 5/5 | Fixture, percentiles y adapter Canvas2D |
| Render Node | 5/5 | Referencia, codec y comparación |
| Tipos + matemáticas | 20/20 | Compilación y tests Rust sin dependencias externas |
| Assets + documento | 14/14 | Compilación y tests Rust; JSON excluido |
| TOTAL | 83/83 | 0 fallos; 49 Node + 34 Rust |

### Validación de entrega v0.0.15

Verificador sin flags ejecutado en el entorno de entrega con Node v22.16.0: UI 26/26, contratos 15/15, laboratorio 5/5, referencia gráfica Node 5/5; total 51/51. Incluye 2 comprobaciones nuevas de rutas y correspondencia de comandos. La suite `tests/undo.rs` contiene 12 pruebas nativas nuevas; el compilador no está disponible en el entorno de entrega. Ejecutar `python scripts/verificar.py --core` en Windows para confirmar la regresión nativa y el nuevo crate. No se afirma que las 46 pruebas Rust esperadas hayan pasado. No se recibieron resultados de `--native` ni benchmarks.

### Validación de entrega v0.0.16

Verificador sin flags, Node v22.16.0: 26 UI + 15 contratos + 5 laboratorio + 5 referencia + 7 bridge = 58/58. Se actualizó una aserción histórica que exigía ausencia de flush-engine, conservando las comprobaciones de aceptación pendiente. Se verificaron siete recursos HTTP (entrada, App, Workspace, StatusBar, contratos, adaptador, React) y respuesta 404 del bridge desactivado. Prueba de proceso/HTTP con doble Node, no Rust. 5 nuevas pruebas Rust en `session.rs` y `query.rs`; se espera ejecutar 51 tests Rust de núcleo (34 de v0.0.14 + 12 de v0.0.15 + 5 nuevos). `--core` no compila wire; el smoke test usa un ejecutable Cargo con feature wire. No se afirma aprobación hasta ver resultados.

### Validación de entrega v0.0.17

Verificador sin flags en Node v22.16.0: 26 UI + 15 contratos + 5 lab + 5 render + 7 bridge + 5 geometría = 63/63, 0 fallos. Las nuevas comprobaciones cubren normalización del arrastre, proporción, rechazo de entradas inválidas, permisos HTTP con doble Node y rutas/transpilación sintáctica TS/TSX. Se escribieron 5 nuevas pruebas Rust; se esperan 56 pruebas Rust del núcleo, sin afirmar ejecución. `--core` incluye flush-geometry y el test de transacción estructural; el smoke nativo sigue requiriendo Cargo con feature wire. No hay typecheck integral, navegador interactivo ni compilación Rust de esta entrega. La última validación Rust comprobada sigue siendo el resultado CMD de v0.0.14.

### v0.0.19 · Persistence

`flush-io` añade contenedor ZIP almacenado de dos entradas (manifest.json y project.json); SHA-256, tamaño, identidad, esquema, validación de snapshot; bloqueo cooperativo, comparación de fingerprint al guardar, temporal en el mismo directorio, sync y reapertura, copia `.bak` y reemplazo. Primera creación create-only. Recuperación explícita hacia un archivo nuevo y rechazo de versiones desconocidas. Escenas en snapshot único; no extrae entradas ni carga enlaces externos. Rechaza assets embebidos hasta disponer de blobs.

Host local con `--new-project` o `--project`, guardado Ctrl+S vía operación save con revisión esperada, sin ruta recibida del navegador. El guardado no altera historial ni revisión. Reapertura por reinicio del host, con nuevo historial de sesión. No hay selector de archivos, Save As, autosave, journal de transacciones ni migración real. La interfaz offline y fixture se conservan. ADR-0007 propuesta, backend A01 abierto.

Validación: 73/73 Node (26 UI, 15 contratos, 5 lab, 5 render, 8 bridge, 5 geometry, 6 selection, 3 persistence). Seis pruebas Rust escritas: roundtrip, backup/recuperación/conflicto, corrupción/versiones, original corrupto, lock, hash incorrecto y entrada no permitida. Smoke nativo de reapertura, IDs, movimiento, revisión, backup, conflicto y permisos listo, sin ejecutar. No compilador Rust en entorno de entrega; no se certifica guardado en Windows ni durabilidad ante apagado.

### Validación de entrega v0.0.18

Verificador sin flags en Node v22.16.0: 26 UI + 15 contratos + 5 lab + 5 render + 8 bridge + 5 geometría + 6 selección = 70/70, cero fallos. Se añadieron seis tests T01 (pintura superior, bloqueo y visibilidad, esquinas, transformación inversa, trazo, límites/multiselección, comando TRF y transpilación) y uno de rechazo de filas de host antiguo; se amplió la prueba de lista permitida HTTP. En Chromium local aislado, usando Workspace y una proyección simulada, se verificó selección por clic, arrastre sin confirmaciones intermedias, una llamada de traslado al soltar, cancelación mediante Escape y refresco de posición en P01. Captura `loosh_v018_selection_preview.png` corresponde a dicha prueba, no a una ejecución Rust. Se amplió la prueba Rust existente de geometry para verificar metadatos y el smoke nativo para comprobar traslado múltiple y undo/redo exactos; no se ejecutaron porque no hay compilador en el entorno. Se mantienen 56 tests Rust de núcleo esperados, no certificados. No se hizo typecheck integral ni prueba Windows nueva.

### v0.0.20 · Nested Editing (V02 inicial)

Nuevas rutas del inventario: `engine/crates/flush-document/src/hierarchy.rs`, `engine/crates/flush-commands/src/hie.rs`, `engine/crates/flush-engine/tests/anidacion.rs`, `tests/aceptacion/v02-anidacion.md`. HIE-002 (agrupar), HIE-003 (desagrupar) y TRF-011 (cambiar padre) registrados como código pendiente de prueba nativa. Agrupación limitada a 2–128 hermanos contiguos, misma capa; grupo neutro con matriz identidad. Reparent de una entidad en la misma capa, destino grupo o raíz, al final del orden del destino, preservación de matriz global mediante inversa y descomposición canónica QR con escala firmada y sesgo X. Se rechazan ciclos, singularidades, pérdida numérica excesiva, bloqueos y grupos con apariencia/recursos/extensiones al desagrupar. Los parches estructurales almacenan los registros cambiados (máximo 256 y estimación de 1 MiB, un parche jerárquico por transacción), restauran exactamente valores e IDs al deshacer/rehacer y conservan contador monotónico. Proyección de geometría recorre capas y grupos, matrices globales, visibilidad/bloqueo heredados. P03 consume entidades reales paginadas, permite entrar/salir, seleccionar grupos y ejecutar comandos; T01 solo selecciona y mueve hojas inmediatas del contexto. T14 solo crea en raíz; P01 sigue lectura de hojas. Los grupos no se mueven desde canvas. Sin edición de capas, T02, drag/drop nativo, transformadores ni composición de apariencia de grupos. Diseño general intacto. Persistencia usa el modelo existente; no certificada con jerarquías todavía.

Validación de entrega: 76/76 Node (26 UI, 15 contratos, 5 lab, 5 render, 8 bridge, 5 geometry, 9 selection, 3 persistence), cero fallos. Tres pruebas nuevas: contexto, comandos y rutas; prueba HTTP ampliada para permitir solo comandos explícitos de jerarquía. Cuatro pruebas nativas escritas en anidacion.rs: agrupación/ID/orden/undo, reparent afín con reflexión y sesgo/desagrupación, ciclo/bloqueo/no contigüidad/singularidad y proyección heredada. Se amplió el smoke de bridge para agrupar, reparent, desagrupar y undo/redo. Servidor offline: ocho recursos HTTP respondieron 200. Sin rustc, sin typecheck integral y sin prueba de interacción del navegador en esta entrega. No se han validado V01, V02 ni A01. La primera ejecución Rust en Windows v0.0.14 sigue siendo la última evidencia nativa disponible.

### v0.0.21 · Transformation Engine (V02 parcial)

Nuevas rutas del inventario: `apps/editor/src/tools/T03-free-transform.ts`, `T04-rotate.ts`, `T05-scale.ts`, `T06-skew.ts`, `T07-pivot.ts` (mismo directorio). TRF-002/003/004/005 incorporan rotación, escala firmada, sesgo y pivote persistente con preservación opcional de apariencia. Se aplica el delta afín en escena/padre/local (pivote en escena/local), se reconstruye Transform mediante descomposición canónica y tolerancia 1e-9. Un parche completo por objeto conserva authored values antes/después; undo/redo exacto, selección de ancestro evita duplicar transformación lineal, se rechazan singularidad y locks heredados o descendientes bloqueados. La UI usa manipuladores AABB de escena, esquina opuesta como anclaje de escala, centro para sesgo, pivote individual real o centro de selección para rotación. T07 mueve el pivote de un rectángulo conservando apariencia. Shift: escala uniforme y ajuste angular 15°, Escape cancela. Preview SVG temporal y una transacción al soltar. GeometryRow incluye pivot local. Wire y allowlist HTTP ampliados; recompilar el host. El catálogo registra 18 handlers iniciales escritos, no aceptados.

Validación: 82/82 Node (76 regresiones + 6 pruebas T03–T07); prueba HTTP de permisos ampliada; 10 recursos del servidor offline comprobados con HTTP 200. Cuatro pruebas Rust añadidas en anidacion.rs: matrices globales de objetos anidados, reflexión, preservación de pivote, sesgo local, undo/redo, bloqueo/singularidad y ancestro/descendiente. Smoke wire ampliado para los cuatro IDs. Sin rustc en entorno de entrega, sin typecheck integral ni prueba de gestos en navegador; evidencia Rust previa sigue siendo v0.0.14 en Windows. No se certifican V01/V02/A01. Sin nuevas dependencias. Límites provisionales: gesto de escala con magnitudes 0.01–100, un pivote individual; manipuladores solo para hojas visibles seleccionadas, P02 avanzado, P01 editable, snapping geométrico y alineación real pendientes. La elección de AABB y anclajes es inicial, revisable. No se cambia layout general.

### v0.0.22 · Timeline Engine (V03 parcial)

Se implementó `flush-animation` (time.rs, tracks.rs, evaluate.rs), `flush-commands/tim.rs` y `ani.rs`. Tiempo racional reducido en segundos, no negativo, componentes hasta 10^12, comparación exacta con u128 y conversiones de frame racional. Las claves se guardan por composición con IDs del asignador persistente, un track por entidad/canal, tiempos únicos y dentro de [0,duración). Canales: `transform.position` Vec2 local y `appearance.opacity` escalar de rectángulos. Interpolación lineal o step del segmento saliente; antes/después se conserva el extremo; vacío usa constante. Evaluación de geometría por instante no modifica documento ni revisión.

Comandos TIM-013 (crear/eliminar track), ANI-001/002/003/004/007 (crear, borrar, mover, editar valor e interpolación de una clave). Parches antes/después por track y contexto Timeline; movimientos absolutos con colisión rechazada, subconjunto experimental de DTOs. 24/255 IDs con código inicial, no aceptación final. Consultas wire `tracks` (1–2 por página) y `geometry_at`; respuesta de esta última sigue siendo geometry. No se conectan P10/P12, no hay reproducción ni exportación, no hay easing Bézier ni auto-key. Se bloquea reagrupación de composiciones con tracks para no reinterpretar trayectorias sin compensación. Guardado nuevo esquema 2, lectura/migración de 1 sin tracks; 1.0 de contenedor histórico sigue siendo corte anterior. Nuevas escrituras no compatibles con lectores anteriores. Límites provisionales: 1024 tracks y 32768 claves por escena, 4096 por track, 8192 registros de clave guardados en parches por transacción; posición limitada a ±10^9. Sin nuevas dependencias externas obligatorias ni cambios en diseño.

Evidencia: `python scripts/verificar.py` sin flags: 87/87 Node (82 regresiones y 5 nuevas de rutas, contratos, validación de valores, proyección temporal y permisos). 7 pruebas unitarias en animation, 3 de integración en query.rs y 1 de migración JSON escritas, sin rustc en entorno. Smoke `scripts/test-animation-native.mjs` preparado para interpolación lineal/step, colisión, undo/redo y reapertura. No hay nueva evidencia de compilación Rust, ejecución nativa, navegador o typecheck integral. Se conserva la evidencia histórica de Windows v0.0.14. V03 sigue abierto.

### Cobertura del inventario (auditoría de archivos)

Se cotejaron las 337 rutas con el ZIP anterior (93 presentes en la auditoría de v0.0.14), el ZIP del usuario (94) y la entrega v0.0.15 (104). La entrega v0.0.15 añadió 10 rutas. La v0.0.16 añade otras 9, para 113 presentes y 224 ausentes. La v0.0.17 incorpora otras 5 rutas: 118 presentes y 219 ausentes. La v0.0.18 añade T01: 119 presentes y 218 ausentes. La v0.0.19 añade ocho rutas de V01: 127 presentes y 210 ausentes. La v0.0.20 añade cuatro rutas V02: 131 presentes y 206 ausentes. La v0.0.21 añade cinco rutas V02: 136 presentes y 201 ausentes. La v0.0.22 añade siete rutas V03: 143 presentes y 194 ausentes. La v0.0.23 añade ocho rutas V03: 151 presentes y 186 ausentes; fixture binaria pendiente. v0.0.24 añade dos rutas V01 (153 presentes y 184 ausentes). v0.0.25 añade `paths.rs` de V04 (154 presentes y 183 ausentes). v0.0.26 amplía `paths.rs` sin añadir rutas: 154 presentes y 183 ausentes. v0.0.27 incorpora T09-pen.ts: 155 presentes y 182 ausentes; V04 2/27. v0.0.28 incorpora T02-direct-selection.ts (156 presentes, 181 ausentes; ruta de V02, V04 sigue 2/27). v0.0.29 añade T15 y T16 (158 presentes, 179 ausentes; V04 4/27). v0.0.30 añade T10 y T11 (160 presentes, 177 ausentes; V04 6/27). v0.0.31 añade regions.rs y tests/regions.rs (162 presentes, 175 ausentes; V04 8/27). v0.0.32 amplía regions.rs y tests/regions.rs sin añadir rutas (162 presentes, 175 ausentes; V04 8/27). v0.0.33 amplía las mismas rutas de regiones sin añadir rutas (162 presentes, 175 ausentes; V04 8/27). v0.0.34 añade T19-fill.ts (163 presentes, 174 ausentes; V04 9/27). v0.0.35 añade T18-knife.ts (164 presentes, 173 ausentes; V04 10/27). v0.0.36 añade T12-eraser.ts (165 presentes, 172 ausentes; V04 11/27). v0.0.37 añade T13-line.ts (166 presentes, 171 ausentes; V04 12/27). v0.0.38 añade T22-stroke.ts (167 presentes, 170 ausentes; V04 13/27). v0.0.39 añade T23-width.ts (168 presentes, 169 ausentes; V04 14/27). v0.0.40 añade T21-gradient.ts (169 presentes, 168 ausentes; V04 15/27). v0.0.41 añade T20-eyedropper.ts (170 presentes, 167 ausentes; V04 16/27). v0.0.42 añade P07-color-swatches.tsx (171 presentes, 166 ausentes; V04 17/27). v0.0.43 añade P08-brushes.tsx (172 presentes, 165 ausentes; V04 18/27). v0.0.44 añade art_layers.rs y P04-drawing-layers.tsx (174 presentes, 163 ausentes; V04 20/27). v0.0.45 añade text.rs y T17-text.ts (176 presentes, 161 ausentes; V04 22/27). v0.0.46 añade flush-io/src/svg.rs y flush-export/src/svg.rs (178 presentes, 159 ausentes; V04 24/27). v0.0.47 amplía el rasterizador y la exportación PNG sin añadir rutas del inventario (178 presentes, 159 ausentes; V04 24/27). v0.0.48 añade palette.rs, hebilla.rs y v04-hebilla.md (181 presentes, 156 ausentes; V04 27/27). v0.0.49 añade exposure.rs (182 presentes, 155 ausentes; V05 1/8, V04 27/27). v0.0.50 añade drawings.rs (183 presentes, 154 ausentes; V05 2/8). v0.0.51 añade drw.rs (184 presentes, 153 ausentes; V05 3/8). v0.0.52 añade P11-x-sheet.tsx (185 presentes, 152 ausentes; V05 4/8). Se excluyen .git y artefactos generados. Presencia de fichero no equivale a aceptación.

| Hito | Rutas previstas | Presentes | Estado del hito |
| --- | --- | --- | --- |
| A00 | 19 | 19 | Propuestas; aprobación pendiente |
| A01 | 38 | 36 | Sin Cargo.lock ni shader productivo |
| V01 | 83 | 68 | Documento, comandos, bridge, geometría, selección y persistencia parcial; UI mixta |
| V02 | 15 | 13 | UI, jerarquía y transformaciones iniciales; nativo pendiente |
| V03 | 18 | 17 | UI temporal conectada, exportación escrita; fixture y validación nativa pendientes |
| V06 | 7 | 1 | Biblioteca mock |
| V04 | 27 | 27 | Inventario presente; aceptación abierta, paletas aisladas y prueba de hebilla escrita; integración y robustez pendientes |
| V05 | 8 | 4 | Exposiciones, dibujos y DRW experimentales; P11 offline editable; integración documental y aceptación pendientes |
| V07–V18 | 122 | 0 | Futuros |
| Total | 337 | 185 | 54.90 % presencia, no avance funcional |

Observación: se corrigió el encabezado del README y la versión npm/lock a 0.0.15; el ZIP recibido ya contenía una ruta adicional respecto del corte previo. Los nombres internos flush-* no se migran en esta versión.



### v0.0.23 · First Animation (V03 parcial)

P10 y P12 consumen tracks confirmados en modo Rust, con edición numérica de valores/frames, selección de claves e interpolación Linear/Step. Seek consulta `geometry_at`, sin mutar revisión; reproducción usa reloj monotónico y omite frames cuando el host tarda. El modo de vista temporal bloquea las mutaciones geométricas y vuelve a edición mediante el control correspondiente; inspector muestra propiedades base. P11 permanece pendiente. Se muestran como máximo 64 tracks y un millón de frames; la selección de track no se comparte entre P10/P12.

`flush-export`: exportación CLI desde la primera composición del documento guardado, sesión inmutable, rango inclusivo cero-based, carpeta inexistente, RGBA8 transparente, rectángulos afines con fill sólido y alpha normal, contornos miter/round limitados y sin AA; rechaza blend no normal y bevel. Límite 600 frames, 500 millones de píxeles acumulados, 16,777,216 por superficie; marcador COMPLETE al finalizar. EXP-002 tiene admisión de trabajo externo y no se añade al dispatcher de edición ni al historial. 24 handlers documentales/de sesión ya escritos + un trabajo externo inicial. ADR-0015 y ADR-0022 son propuestas. Fixture `fixtures/escenas/dos-claves.flush` pendiente de generación tras validación nativa; no se incluye binario no comprobado.

Evidencia: `python scripts/verificar.py` sin flags: 92/92 Node (87 regresiones + 5 nuevas). Tres pruebas unitarias Rust de raster y una prueba de integración de reapertura/exportación escritas, no ejecutadas. Smoke nativo extendido con comparación de píxeles decodificados en frames 0, 12 y 24 y generación optativa de fixture. No hay evidencia nueva de Rust ni typecheck integral. V03 permanece abierto.

### v0.0.24 · Native Consolidation (A01 / V01–V03)

Dos rutas nuevas del inventario V01: `engine/crates/flush-engine/tests/objeto.rs` y `tests/aceptacion/v01-objeto.md`. La prueba Rust escrita cubre creación por dispatcher, traslado, undo/redo, contenedor guardado, fingerprint, identidad y proyección geométrica tras reapertura. Requiere wire. El flujo manual sigue pendiente.

Se incorpora `scripts/validate-native.py`: nueve etapas con informe JSON, salida y código por comando, prerequisitos y aislamiento Cargo mediante copia de 11 crates y fixture de laboratorio. `scripts/verificar.py --core-only` permite ejecutar solo rustc directo sin repetir regresiones JS. Se conserva el workspace raíz, el arranque offline, el formato de archivos y el diseño. `docs/NATIVE_VALIDATION.md` documenta comandos y pruebas manuales. Los scripts auxiliares no cuentan como nuevas rutas arquitectónicas del inventario.

Evidencia de entrega: ejecución del validador en Linux, 92 pruebas Node y cuatro Python superadas; etapa de toolchain bloqueada por `rustc` ausente; siete etapas omitidas por dependencia. No se ejecutó Cargo, el bridge ni la exportación Rust. No se generó fixture binaria ni lockfile de producción. No hubo typecheck integral ni prueba visual nueva. Los 34 tests Rust históricos (v0.0.14, Windows) siguen siendo la única evidencia nativa recibida. A00, A01 y V01–V03 permanecen abiertos. Se recomienda revisar los resultados de consolidación antes de integrar V04 en el documento productivo.

### v0.0.25 · Vector Topology (V04 inicial)

Nueva ruta de inventario `engine/crates/flush-geometry/src/paths.rs`. Modelo authored independiente del documento y renderer: GeometryId, VertexId y SegmentId existentes, contornos abiertos/cerrados ordenados, controles cúbicos absolutos en coordenadas locales, winding NonZero/EvenOdd almacenado. Elevación de grado de líneas y cuadráticas a cúbicas, evaluación de Casteljau, edición de controles, movimiento de anclas con desplazamiento de controles incidentes, inversión de contorno y subdivisión conservando el ID original en la primera mitad. SplitRemap permite trasladar el parámetro de una selección a cualquiera de las dos mitades; inversión conserva IDs y convierte t en 1−t. Los cambios complejos validan una copia temporal y no alteran la fuente si fallan. Límites provisionales: 1024 contornos, 16384 segmentos, coordenadas finitas ±10^9. Mínimo dos anclas por contorno; los IDs nuevos los proporciona el llamador (la no reutilización histórica se deberá garantizar al integrar el allocator del documento). El índice de contorno no es persistente. Cruces y coincidencias se permiten en el trazado authored, no implican una región válida.

No se añaden dependencias externas, solo dependencia interna de flush-types. `verificar.py` enlaza esa dependencia en ambas compilaciones directas de geometry. No se toca el formato de archivo, documento, handlers, herramientas, renderer ni layout. Las primitivas rectangulares existentes se conservan. ADR-0010 sigue propuesto: todavía no hay DCEL, regiones, booleanas, teselación ni validación de intersecciones; no se certifica V04. A01–V03 permanecen pendientes de aceptación nativa y visual. Se avanza en un módulo aislado por indicación de continuar, sin cerrar los gates anteriores.

Evidencia: `python scripts/verificar.py` sin flags: 94 Node (92 anteriores + 2 comprobaciones estáticas de ruta/enlace); `python scripts/test-validation.py`: 4 Python aprobadas. Diez pruebas unitarias Rust de paths escritas (cadena, IDs duplicados, elevación de grado, división/remapeo, cierre, tangentes, atomicidad, inversión y límites). No se ejecutaron por ausencia de rustc. No hay nuevas pruebas de UI ni typecheck integral. Cobertura 154/337, V04 1 ruta presente.

### v0.0.26 · Bézier Engine (V04)

Se amplía `engine/crates/flush-geometry/src/paths.rs` (ruta existente). `CubicBezier` representa cuatro controles validados en coordenadas locales; `VectorPath::curve` resuelve un SegmentId sin alterar topología. Evaluación y subdivisión de Casteljau compartidas con el modelo authored; primera y segunda derivadas analíticas, tangente unitaria opcional (None en derivada nula), raíces interiores por eje mediante cuadrática normalizada con fórmula estable, límites del centro de línea por extremos y endpoints, unión de bounds de todos los contornos. No incluye grosor, transformaciones de escena, curvatura ni arclength; extremos y bounds en f64, no certificados por aritmética de intervalos. Una raíz estacionaria no necesariamente es un extremo estricto.

`flatten(tolerance,max_edges)` devuelve muestras ordenadas con parámetro original t y coordenadas locales. Subdivisión adaptativa con cota matemática de desviación punto a punto respecto de la cuerda: se compara la cúbica con la cuerda elevada a grado 3; la norma de sus diferencias en los dos controles interiores acota el error en aritmética real. Este criterio detecta retroceso colineal y curvas de extremos coincidentes. En f64 se reserva un margen provisional de 128 epsilon por escala (no garantía certificada); tolerancias inferiores al margen se rechazan, al igual que presupuesto de aristas agotado, datos inválidos y profundidad excesiva. Máximo 65 536 aristas por llamada y profundidad 32. Tolerancia en unidades locales, no en píxeles de pantalla; el futuro renderer deberá convertirla según transformación y zoom. No se devuelven aproximaciones parciales si falla una llamada.

Evidencia: `python scripts/verificar.py` sin flags: 96/96 Node (94 regresiones + 2 comprobaciones estáticas de API/rutas y límites). `python scripts/test-validation.py`: 4/4 Python. Doce nuevas pruebas Rust escritas (derivadas, diferencias finitas, tangentes, límites analíticos, curva constante, retroceso colineal, extremos coincidentes, muestreo adaptativo, límites, subdivisión y resolución de segmentos); no ejecutadas por ausencia de rustc. No se realiza una nueva prueba de navegador ni typecheck. Sin nuevas dependencias, rutas arquitectónicas, handlers, persistencia de paths o cambios visuales. Se conservan las primitivas rectangulares, y A01–V03 continúan abiertos. La siguiente entrega propuesta es T09 Pen Tool, con integración del path en documento y puente según su alcance.

### v0.0.27 · Pen Tool (V04)

Nueva ruta del inventario: `apps/editor/src/tools/T09-pen.ts`. T09 construye un borrador local con clics y arrastre de tangentes; modo suave refleja el control entrante, modo esquina deja el entrante en el ancla. Clic cerca del primer vértice (9 px de tolerancia visual) cierra con al menos tres anclas; Enter confirma abierto (mínimo dos, solo trazo); Backspace retira última ancla; Escape cancela. Se congelan opciones y revisión al comenzar; se cancela el borrador ante cambio de herramienta, contexto o revisión. El gesto confirma un solo comando `VEC-001`. P02 usa sus controles de relleno, trazo y tipo de punto existentes; snapping general y edición posterior de vértices no implementados.

`ComponentMap.vector_path` almacena VectorPath tipado, exclusivo con rectangle. El comando crea una entidad raíz de capa editable, ancla el origen local en el primer punto y reserva IDs de geometría, vértices y segmentos en el allocator del documento; `Project::validate` comprueba unicidad global y high-water mark. Parche InsertRoot conserva identidad y datos al rehacer. Límite provisional de 1024 anclas por contorno y 8192 segmentos de paths creados por escena, 2048 objetos geométricos. No se admite dibujo dentro de grupos. El modo wire incorpora DTO y permiso explícito; proyección SVG con kind, bounds_origin y fill_rule, selección de relleno y trazo vía SVG, límites locales y P01/P03. El exportador de PNG rechaza paths visibles explícitamente; no rasteriza paths todavía. La animación de opacidad de paths queda pendiente. No se modificó la distribución visual ni se añadieron dependencias externas; serde del componente usa la dependencia ya existente.

Persistencia: snapshot y contenedor pasan a esquema 3, lectura de 1/2 migra solo documentos sin paths; los nuevos guardados exigen lector 3. Mantener una copia de los archivos importantes hasta validar. `scripts/test-pen-native.mjs` crea archivo temporal, verifica creación, proyección, undo/redo y reapertura; incluido en etapa 08 del verificador. No se ejecutó por ausencia de rustc. Tres pruebas Rust añadidas en geometry.rs y query.rs, sin ejecutar. `python scripts/verificar.py` sin flags: 101/101 Node (5 nuevas), `python scripts/test-validation.py`: 4/4 Python. No typecheck integral ni ejecución visual en Chromium. Consolidación A01–V03 y aceptación V04 siguen abiertas. Cobertura 155/337 (46.0 %), V04 2/27 (7.4 %), 25 handlers iniciales registrados.

### v0.0.28 · Direct Selection (T02; ruta V02, desarrollo vectorial V04)

Nueva ruta `apps/editor/src/tools/T02-direct-selection.ts`. El modo de escritura muestra anclas, controles no coincidentes y marcadores de subdivisión al seleccionar un único path en T02. Arrastrar vértice preserva desplazamientos de controles incidentes; arrastrar control edita una tangente independiente, Shift refleja el control opuesto y Alt+arrastre de ancla permite sacar el control saliente. Clic en marcador subdivide en t=0.5. Previsualización local sin mutar Rust; confirmación única al soltar; Escape cancela. Conversión afín escena→local; selección de objetos no mueve el documento en T02. Los controles P02 de modo y tolerancia no están conectados todavía; no se seleccionan regiones, ni segmentos completos, ni se elimina un vértice. Handles superpuestos y escalabilidad visual quedan pendientes. Sin cambios de layout.

Handlers VEC-004, VEC-006, VEC-007: payload wire experimental local con composición, entidad e ID de vértice/segmento; no es el contrato definitivo SubelementAddress. Se validan bloqueo heredado, geometría, parámetros y presupuesto. Subdivisión conserva el ID del primer segmento y asigna dos IDs nuevos, sin reutilizar el allocator al deshacer. Historial utiliza parche de registros de entidad antes/después; invalidación geométrica y de bounds. Topología tipada incluida en GeometryRow; schema 3 sin cambios. Se mantiene el límite de respuesta del transporte; falta validar tamaños máximos con topología completa. PNG de paths sigue no soportado. No se añaden dependencias.

Evidencia: `python scripts/verificar.py` sin flags, 107/107 Node (6 nuevas pruebas de handles, coordenadas, preview, tangentes, split, transpilación y permisos); `python scripts/test-validation.py`, 4/4 Python. Tres pruebas Rust nuevas en geometry.rs y smoke ampliado en test-pen-native.mjs (etapa 08) escritos, no ejecutados; sin rustc, typecheck integral ni prueba visual de navegador. A01–V04 continúan abiertos. Cobertura 156/337 (46.3 %); V04 2/27 (7.4 %), porque T02 se clasifica en V02. 28 handlers iniciales escritos, no aceptados.

### v0.0.29 · Parametric Shapes (T15/T16; V04)

Dos nuevas rutas del inventario: `apps/editor/src/tools/T15-ellipse.ts` y `T16-polygon.ts`. Gestos de arrastre en modo Rust de escritura, preview SVG temporal, Shift mantiene proporción, Escape cancela, una transacción VEC-003 al soltar. P02 conecta elipse/círculo/arco, inicio y barrido firmado en grados, lados (3–64), estrella por radio interior (5–100 %), radio de esquina, relleno y trazo. Arcos abiertos sin relleno; barrido absoluto 0.01° a menos de 360°. Elipse y arco aproximados con cúbicas de hasta 90°, polígonos inscritos en el rectángulo arrastrado; redondeo por recorte de aristas (máximo 49 % por extremo) y fillet cuadrático convertido a cúbico, no arco circular exacto. Parámetros se almacenan junto con una proyección cúbica validada, con IDs persistentes; P01 muestra parámetros de solo lectura. Edición paramétrica posterior mediante inspector pendiente.

VEC-017 convierte una primitiva nueva a trazado libre (T02, seleccionar una primitiva y pulsar Enter), conserva IDs de entidad, geometría, vértices y segmentos; deshacer restaura parámetros. T02 no expone manipuladores hasta convertir; el motor rechaza edición de vértices/tangentes/subdivisión mientras haya parámetros. Rectángulo previo mantiene su representación y su conversión queda pendiente. Ambos comandos usan parches reversibles y validación de permisos, bloqueo, presupuesto e identidad. El formato pasa a esquema 4 para impedir que lectores antiguos pierdan parámetros; lee esquemas 1–3 compatibles. El smoke ampliado en `test-pen-native.mjs` comprueba elipse, arco, estrella, conversión, undo y reapertura. Exportación PNG de paths, edición dentro de grupos y snapping avanzado permanecen pendientes. No hay cambios en layout ni dependencias nuevas.

Evidencia: `python scripts/verificar.py` sin flags, 113/113 Node (6 nuevas); `python scripts/test-validation.py`, 4/4 Python. Cuatro pruebas Rust en primitives.rs y dos en geometry.rs escritas, no ejecutadas; sin rustc, wire nativo, typecheck integral o prueba visual de navegador. A01–V04 abiertos. Cobertura 158/337 (46.9 %), V04 4/27 (14.8 %), 29 handlers iniciales escritos. Siguiente: v0.0.30 Pencil & Brush.

### v0.0.30 · Pencil & Brush (T10/T11; V04)

Dos rutas del inventario: `apps/editor/src/tools/T10-pencil.ts` y `T11-brush.ts`. T10 recoge Pointer Events (incluidos eventos coalescidos cuando están disponibles), convierte coordenadas a escena, filtra muestras cercanas y aplica una pasada de suavizado simétrico con extremos fijos, simplificación Ramer–Douglas–Peucker y controles cúbicos derivados de vecinos. El ancho, suavizado y simplificación se conectan a P02. No se promete ajuste óptimo de curvas ni cota de error de la cúbica final; el umbral RDP se aplica a la polilínea suavizada.

T11 en modo vectorial genera un contorno cerrado relleno a partir de la línea central, normales promediadas y extremos redondeados aproximados por segmentos. Presión de pen normalizada 0–1 con ancho mínimo del 10 %; ratón y presión desactivada usan ancho completo. Un clic de pincel genera un punto poligonal de 16 vértices. Se conserva variación de presión durante la simplificación; no se guardan muestras crudas ni perfil editable de presión. El contorno puede auto-intersectarse en giros cerrados; no hay unión de dabs, resolución de regiones ni pincel raster. P02 ofrece tamaño, presión, suavizado y simplificación; selector Raster informa pendiente V07, no escribe. Color provisional fijo; biblioteca de presets P08 pendiente.

Ambos usan VEC-001 existente, con borrador local, una transacción al soltar y cancelación en Escape/pointercancel/pérdida de captura, cambio de contexto/revisión o vista. Límite 4096 muestras por gesto y 1024 anclas por contorno; se rechaza exceder presupuestos, no se confirma un trazo truncado. El lápiz no crea objetos con un clic aislado. Se conserva schema 4 y no se cambia el número de handlers (29); T02 permite edición geométrica posterior de los contornos, no del perfil original. Persistencia, undo/redo y selección reutilizan los mecanismos existentes. No hay cambios de layout ni dependencias nuevas.

Evidencia: 122/122 Node mediante `python scripts/verificar.py` sin flags (9 nuevas: muestreo, límites, suavizado, simplificación, comandos, presión, punto, transpilación y manejadores con viewport simulado; no navegador real), 4/4 Python mediante `python scripts/test-validation.py`. Smoke nativo ampliado en `scripts/test-pen-native.mjs` (etapa 08), no ejecutado. Sin nuevas pruebas Rust ni compilación Rust, typecheck integral, gestos Chromium ni tableta física. No se valida exportación PNG de paths. A01–V04 abiertos; cobertura 160/337 (47.5 %), V04 6/27 (22.2 %). Siguiente: v0.0.31 Curve Intersections.

### v0.0.31 · Curve Intersections (V04)

Se incorporan dos rutas del inventario: `engine/crates/flush-geometry/src/regions.rs` y `engine/crates/flush-geometry/tests/regions.rs`. La API `intersect_cubics` devuelve candidatos con intervalos de parámetros t/u, posición media, residual y clasificación heurística (transversal, tangente/estacionario, extremo o no resuelto), o coincidencia exacta de controles directa/invertida. `intersect_path_segments` resuelve segmentos authored validados; requiere coordenadas comunes, no aplica transformaciones por sí mismo. Rechazo de pares de cajas de control, subdivisión Casteljau acotada, agrupación de intervalos y refinamiento local Newton amortiguado/descenso por coordenadas. Una caja puede contener más de una raíz o un falso positivo. No es un aislador certificado; sin garantía de robustez topológica en f64. Tolerancias provisionales por defecto: 1e-5 en parámetros, 1e-6 en residual espacial; margen de redondeo dependiente de escala, error si tolerancia menor o igual a ese margen. Máximo 262144 visitas, 2048 hojas y 64 niveles; sin resultados parciales cuando se agota el presupuesto.

`split_transverse_pair` permite subdividir dos paths distintos con parámetros interiores explícitos, residual bajo el margen y tangentes no casi paralelas. Usa copias, valida ambas, conserva IDs originales de primeras mitades y devuelve remapeos. No suelda vértices ni crea regiones. Sin integración documental/undo/redo, comandos nuevos, cambios UI, esquema 4 o dependencias externas. Coincidencias parciales, curvas constantes, autointersecciones de una cúbica, grafo planar, winding evaluado, relleno, booleanas y elección DCEL pendientes; los resultados son candidatos para revisión, no topología definitiva. 29 handlers escritos se mantienen. ADR-0010 sigue propuesta.

Evidencia: `python scripts/verificar.py` sin flags: 124/124 Node (122 anteriores y dos comprobaciones estáticas); `python scripts/test-validation.py`: 4/4 Python. Catorce pruebas Rust de integración escritas (cruces simples/múltiples, tangencia, extremo, disyunción, coincidencia, presupuestos, precisión, subdivisión, atomicidad y resolución por ID), añadidas al verificador directo y a Cargo por convención, no ejecutadas por ausencia de rustc. Sin pruebas visuales nuevas ni typecheck integral. A01–V04 abiertos. Cobertura 162/337 (48.1 %), V04 8/27 (29.6 %). Siguiente: v0.0.32 Region Engine.

### v0.0.32 · Region Engine (V04)

Amplía `engine/crates/flush-geometry/src/regions.rs` y `engine/crates/flush-geometry/tests/regions.rs` sin rutas arquitectónicas nuevas. `build_regions` recibe referencias inmutables a paths validados en un sistema común; no aplica transformaciones, no consume candidatos cúbicos de v0.0.31 y no modifica la fuente. Aplana curvas con tolerancia explícita, calcula contactos de cuerdas por pares, subdivide aristas y suelda nodos dentro de tolerancia. Conserva procedencia GeometryId/SegmentId e intervalo t aproximado de cada cuerda. Revisa contactos residuales del grafo poligonal y rechaza solapes, degeneraciones, presupuestos y casos ambiguos detectados. Los índices de vértices/aristas/caras son temporales, no IDs persistentes.

El mapa planar experimental usa dos semiaristas por arista, orden angular y recorridos de cara. Los puentes quedan en el mapa pero no se incluyen en contornos de caras; caras acotadas con anillo exterior, huecos asignados por contención, área neta, muestra y cobertura de winding por fuente (EvenOdd/NonZero). Las líneas abiertas pueden formar fronteras, pero no aportan winding. `locate` distingue Boundary (incluidas líneas colgantes), Exterior y Face(index). Tolerancias locales provisionales: aplanado 0.05 y soldadura 1e-7; máximo 1024 cuerdas de entrada, 4096 aristas derivadas y 4*max_edges contactos; coste cuadrático por pares, sin aceleración espacial. No es topología de curvas certificada, puede alterar contactos al aplanar, no resuelve solapes colineales ni todos los casos degenerados/tangenciales. No hay cierre de huecos configurable, booleanas, integración documental T19, renderer, esquema nuevo ni cambios UI. ADR-0010 sigue propuesta; los 29 handlers se mantienen.

Evidencia: `python scripts/verificar.py` sin flags: 126/126 Node, dos nuevas comprobaciones estructurales; `python scripts/test-validation.py`: 4/4 Python. Trece pruebas Rust nuevas escritas en el suite existente (cuadrado, líneas abiertas, brecha, divisores, huecos, orientación, componentes, arista colgante, lazo autointersectado poligonal, solape rechazado, presupuestos/identidad, lente curva y cobertura de dos formas solapadas); no ejecutadas por ausencia de Rust. No hay nueva prueba visual ni typecheck integral. A01–V04 abiertos. Cobertura 162/337 (48.1 %), V04 8/27 (29.6 %). Siguiente: v0.0.33 Boolean Operations, sobre la representación derivada y sujeto a robustez/validación.

### v0.0.33 · Boolean Operations (V04)

Extiende `engine/crates/flush-geometry/src/regions.rs` y `engine/crates/flush-geometry/tests/regions.rs`. `boolean_paths(a,b,op,options)` recibe dos paths cerrados inmutables, en coordenadas comunes, y construye un mapa planar derivado con los límites previos (1024 cuerdas, 4096 aristas, tolerancias por defecto 0.05 y 1e-7 unidades locales). Selecciona caras según cobertura EvenOdd/NonZero y tabla lógica de Union, Intersection, Difference (A−B) o Xor. Cancela pares de semiaristas en fronteras internas, recorre anillos restantes y exige cadenas cerradas simples, consumo total y consistencia de áreas orientadas. `BooleanResult` devuelve anillos con área firmada, área total, estado vacío y procedencia de cada arista (GeometryId, SegmentId, intervalo t aproximado, decreciente para recorrido inverso). Los originales se conservan. La salida vacía no es error.

La conversión opcional `to_polygon_path(first_id)` genera un path independiente con winding NonZero y líneas elevadas a cúbicas, no curvas recuperadas. El llamador reserva un bloque global fresco de `required_ids()` IDs, incluyendo geometría y dos IDs por arista. Rechaza overflow, bloque cero y colisión con IDs de geometrías de entrada; no puede comprobar otros IDs del documento fuera de su alcance. No hay integración documental, persistencia de procedencia, VEC-012, undo/redo de booleanas ni estilo resultante. No se añade dependencia, ruta inventariada ni se modifica distribución UI/schema 4. No resuelve solapes colineales, operandos idénticos, tangencias degeneradas ni topología cúbica certificada. ADR-0010 sigue propuesta. V04 no aceptado.

Evidencia: `python scripts/verificar.py` sin flags: 128/128 Node, dos nuevas pruebas estáticas; `python scripts/test-validation.py`: 4/4 Python. Doce pruebas Rust escritas (tabla lógica, cuatro operaciones, hueco de hebilla, componentes separados, vacío, contención, winding, procedencia, conversión/identidad y errores) en el suite existente, no ejecutadas por ausencia de rustc. Sin prueba visual ni typecheck nuevos. Cobertura 162/337 (48.1 %), V04 8/27 (29.6 %). 29 handlers iniciales, VEC-012 sigue planificado. Siguiente propuesta: T19 Fill Tool, sujeto a consolidación y robustez nativa.

### v0.0.34 · Fill Tool T19 (V04)

Nueva ruta `apps/editor/src/tools/T19-fill.ts`. VEC-016 inicial (`composition`, `layer`, `point`, `fill`, `gap_tolerance` en wire; contexto Object y permisos del host, revisión esperada) materializa una cara del arreglo de v0.0.32. El motor utiliza paths vectoriales raíz visibles con trazo sólido no transparente, opacidad positiva y sin relleno, en capa Drawing activa visible y desbloqueada. Transforma anclas y controles a escena, construye arreglo con tolerancias por defecto 0.05/1e-7, localiza la cara, crea contornos poligonales cerrados de anillo exterior y huecos (NonZero), reserva IDs nuevos y crea entidad Region Fill sin trazo. Inserta bajo el primer trazo fuente en orden de pintado; una transacción InsertRoot permite undo/redo conservando IDs, sin modificar las fuentes. Exterior, borde y falta de fuentes son no-op. Rechaza composición animada, puntos fuera de escena, tolerancia de cierre distinta de cero, errores de topología y exceso de presupuesto (1024 segmentos entrada/salida, 8192 acumulados). Se conservan las restricciones de cuerdas del arreglo; no garantiza precisión de Bézier ni respeta el espesor del trazo como frontera. Sin cierre de huecos, dependencias vivas, recoloreado por región, grupos, otras capas, rectángulos legacy, fronteras de pinceles rellenos ni raster. Repetir clic crea un nuevo relleno superpuesto. La entidad no se mueve al editar los trazos originales.

P02 mantiene su layout y ofrece modo y cinco colores provisionales; el control de cierre se marca pendiente y se rechazan valores no cero. T19 emite un comando por pointerdown válido, sin repetir en pointerup; pan, modo solo lectura, vista temporal y contexto anidado no editan. Se conserva schema 4 y no se añaden dependencias externas. 30 handlers iniciales escritos, VEC-012 pendiente.

Evidencia: 134 Node (128 regresiones anteriores y seis de T19: contrato, rechazo, clic único, permisos de UI, transpilación y HTTP de mismo origen/escritura), 4 Python. Cuatro pruebas Rust escritas en `flush-commands/tests/geometry.rs` (fuentes e identidad/orden/undo/redo, hueco, exterior/borde/cierre, solapes); no ejecutadas por ausencia de Rust. Sin typecheck integral ni navegador real. Cobertura 163/337 (48.4 %), V04 9/27 (33.3 %). A01–V04 abiertos; siguiente propuesta v0.0.35 Knife Tool.



### v0.0.35 · Knife Tool T18 (V04)

Nueva ruta `apps/editor/src/tools/T18-knife.ts`. Primer corte recto sobre un trazado abierto, raíz, visible, editable, sin relleno ni componente paramétrico, de la capa Drawing activa. T18 exige una entidad seleccionada; arrastra una línea provisional amarilla en escena y confirma un único comando al soltar. Escape, cambios de revisión/vista y modo de solo lectura no confirman. P02 solo ofrece Recto (Libre y snap pendientes). `VEC-009` utiliza una variante wire experimental (`composition`, `entity`, `start`, `end`); el contrato original `target`/`parameter` permanece propuesto. Contexto Object, revisión esperada y permisos del puente. El motor transforma controles a escena, intersecta una cúbica con la recta elevada a cúbica y acepta un solo candidato transversal interior con residual dentro de tolerancia. Sin contacto: no-op. Contacto ambiguo, extremo, tangencia, múltiples cruces, coincidencia, composición animada o entidad no compatible: rechazo. Presupuestos provisionales: 128 segmentos por entidad examinada y 8192 visitas por par; límite de 8192 segmentos documentales. No certifica raíces.

La subdivisión De Casteljau se realiza sobre la curva local sin aproximarla a polígono. Conserva el ID de la entidad, geometría, anclas existentes y primer segmento; reserva tres IDs frescos (dos extremos independientes y segundo segmento). Los dos contornos resultantes quedan dentro de la misma entidad y conservan su apariencia. Una transacción Hierarchy permite undo/redo con IDs estables. No separa objetos, no corta contornos cerrados ni añade una arista de corte, no permite gesto libre, corte de múltiples contactos, selección de varias entidades ni snapping. T02 permite manipular los extremos, pero la resolución de controles coincidentes sigue pendiente. Formato 4 sin cambios; sin dependencias externas ni redistribución de interfaz. 31 handlers iniciales escritos. Las limitaciones de intersecciones de v0.0.31 permanecen.

Evidencia: `python scripts/verificar.py` sin flags: 140/140 Node (134 regresiones + seis nuevas: comando, elegibilidad, gesto único, cancelación/permisos UI, transpilación, permisos HTTP); `python scripts/test-validation.py`: 4/4 Python. Cuatro pruebas Rust escritas en `flush-commands/tests/geometry.rs`: identidad y undo/redo, ausencia de contacto/extremo, rechazo de cerrado/bloqueado, contactos múltiples. No ejecutadas (rustc/Cargo ausentes); no typecheck integral ni navegador real. Cobertura 164/337 (48.7 %), V04 10/27 (37.0 %). A01–V04 abiertos. Siguiente: v0.0.36 Vector Eraser (T12).

### v0.0.36 · Vector Eraser T12 (V04)

Nueva ruta del inventario `apps/editor/src/tools/T12-eraser.ts`; VEC-015 variante experimental de wire (composition, entity, center, radius); el contrato original targets permanece propuesto. En P02 Tamaño es diámetro en unidades de escena (1–500), modo Vector y dureza 100%. En viewport un círculo provisional sigue el puntero durante el gesto y se envía una sola estampación al soltar. No es barrido continuo. Revisión, escena, capa, selección, vista y permisos comprobados; Escape cancela. Raster y dureza variable rechazados, sin redistribución del editor.

`outside_disk_ranges` en paths.rs subdivide cúbicas en espacio escena: descarta solo subcurvas cuyos cuatro controles se encuentran estrictamente dentro del disco con margen; usa cajas de control para excluir el exterior, y conserva celdas ambiguas de diámetro <= 0.01 unidades. Aritmética f64, sin certificación por intervalos. Intervalos retenidos se fusionan; se reconstruyen cúbicas locales mediante De Casteljau, no mediante polígonos. El primer fragmento sobreviviente de cada segmento conserva su ID; los extremos originales retenidos conservan sus IDs. Se crean IDs nuevos para cortes y fragmentos adicionales. Segmentos contiguos conservan su conectividad; los huecos dividen contornos. Si todo se elimina, se borra la entidad raíz y su entrada de capa en un patch Hierarchy reversible. Los demás casos preservan entidad, apariencia y geometría. No-op si no hay subcurvas inequívocamente interiores; los contactos tangenciales no obligan a cortar. Límite provisional 128 segmentos fuente, 256 piezas resultantes, 64 intervalos por segmento, 32768 visitas, profundidad 32, 8192 segmentos de composición; fallo atómico ante exceso. Solo paths abiertos con trazo sólido visible, sin fill, sin primitivos, raíz de capa Drawing visible/editable, sin tracks de composición ni assets/extensiones/descendientes en la entidad. Recorta la línea central, no el contorno exterior del trazo; los caps pueden invadir el círculo. Formato 4 y dependencias sin cambios. 32 handlers iniciales escritos.

Evidencia: `python scripts/verificar.py` sin flags: 146/146 Node (140 anteriores + seis nuevas de contrato, opciones/elegibilidad, gesto, cancelación/permisos, transpilación y HTTP); `python scripts/test-validation.py`: 4/4 Python. Cuatro pruebas Rust en `flush-commands/tests/geometry.rs` escritas: borrado parcial e IDs/undo/redo, total y orden, ausencia de contacto/tangencia/radio inválido, bloqueo y cerrado. No ejecutadas por ausencia de rustc/Cargo; no typecheck integral ni navegador real. Cobertura 165/337 (49.0 %), V04 11/27 (40.7 %). A01–V04 siguen abiertos. Siguiente propuesta: v0.0.37 Line Tool T13.

### v0.0.37 · Line Tool T13 (V04)

Nueva ruta `apps/editor/src/tools/T13-line.ts`. Línea abierta de dos anclas, controles cúbicos colineales a 1/3 y 2/3, sin relleno, VEC-001 existente. Grosor 0.1–100 unidades; color oscuro provisional; cap Butt y join Miter. P02 conserva sus campos y conecta la base angular (Shift) y ajuste. Shift cuantiza la dirección en pasos de 45° desde la base configurable conservando longitud radial respecto al inicio ajustado. Sin Shift, ambos extremos ajustan a cuadrícula visible o guías visibles dentro de tolerancia de pantalla; con Shift el ajuste del extremo final cede a la restricción angular. Sin ajuste conserva coordenadas libres. Previsualización y comando comparten cálculo, una transacción al soltar. Cancela gestos breves, vacíos, no finitos, permisos, vista temporal, contexto anidado, escena/capa/revisión/vista o herramienta cambiadas. Sin nuevas dependencias, esquema ni handlers (32). La edición posterior utiliza T02; snapping a otras geometrías y selección de color real pendientes.

Evidencia: `python scripts/verificar.py` sin flags: 153/153 Node (146 anteriores + siete nuevas pruebas de geometría lineal, ángulo, validación, ajuste, gesto simulado, cancelación y transpilación); `python scripts/test-validation.py`: 4/4 Python. No se modificó Rust ni se ejecutaron pruebas nativas (rustc/Cargo ausentes), typecheck integral o navegador real. Cobertura 166/337 (49.3 %), V04 12/27 (44.4 %). A01–V04 abiertos. Siguiente: v0.0.38 Stroke Engine T22.

### v0.0.38 · Stroke Engine T22 (V04)

T22 conecta APP-002 ya existente a P02, App, Viewport y el puente local con permiso de escritura. Clic en la geometría visible seleccionable superior del contexto actual (relleno o trazo), aplica color sólido de cinco colores provisionales, grosor 0.1–100, extremos Butt/Round/Square y uniones Miter/Round/Bevel. No modifica el relleno ni la topología. Una orden por clic; evita estilo idéntico; bloquea solo lectura, ocupado y vista temporal. El visor SVG ya interpreta cap/join; no se añadió un rasterizador nuevo, perfiles de ancho ni expandir trazo. Sin cambio de esquema, dependencias o distribución. Se conserva el roadmap aprobado sin ampliaciones Illustrator.

Evidencia: `python scripts/verificar.py` sin flags: 160/160 Node, siete nuevas pruebas (opciones, enums, no-op, hit superior y gesto simulado, bloqueo/contexto, transpilación y permiso/origen HTTP). `python scripts/test-validation.py`: 4/4 Python. Se amplió `scripts/test-pen-native.mjs` con estilo, topología, undo/redo y reapertura; no ejecutado por ausencia de rustc/Cargo. Sin typecheck integral ni navegador real. Cobertura 167/337 (49.6 %), V04 13/27 (48.1 %). A01–V04 abiertos. Siguiente v0.0.39 Variable Width T23.


### v0.0.39 · Variable Width T23 (V04)

Ruta nueva del inventario: `apps/editor/src/tools/T23-width.ts`. APP-003 recibe `target` y `profile` (muestras `WidthSample {t,width}`; t es distancia local normalizada, no parámetro cúbico). Perfil simétrico absoluto, interpolación lineal, 2–64 muestras incluyendo extremos, separación mínima 1e-6, ancho 0.1–500; perfil vacío restablece. El núcleo admite un único segmento recto abierto monotónico, sin relleno, extremo plano y sin primitivas. El visor conserva centro e IDs y usa contorno derivado poligonal y límites; hit-test utiliza la silueta. P02 permite Editar/Restablecer y ancho local. Clic cerca del eje de una línea seleccionada genera una transacción; no hay manipulador de arrastre todavía. Edición directa, corte y goma se bloquean mientras exista perfil; otros extremos, curvas, suavizado, asimetría, exportación PNG y controles avanzados pendientes. APP-002 no reescala los anchos absolutos. Esquema 5; lectura de 1–4 compatibles, rechazo de perfil no vacío en esquemas previos. Sin nuevas dependencias ni rediseño.

Evidencia: `python scripts/verificar.py` sin flags: 167/167 Node (siete nuevas pruebas, incluidas simulación de viewport, hit-test, contrato y permisos); `python scripts/test-validation.py`: 4/4. Dos pruebas Rust escritas de perfil, identidad, undo/redo, reset y rechazo atómico; no ejecutadas (rustc y Cargo ausentes). Sin typecheck integral, navegador ni prueba de migración/reapertura nativa. Cobertura 168/337 (49.85 % exacto redondeado a dos decimales), V04 14/27 (51.85 %). A01–V04 abiertos. Siguiente v0.0.40 Gradient Engine T21, una ruta para superar 50 %.


### v0.0.40 · Gradient Engine T21 (V04)

Ruta nueva: `apps/editor/src/tools/T21-gradient.ts`. APP-004 recibe target, channel y GradientSpec; solo channel fill está implementado. Paint conserva Copy mediante dos colores RGBA fijos en los extremos, orientación lineal o radial, coordenadas normalizadas de la caja del objeto y spread Pad/Repeat/Reflect. El radial inicial tiene centro fijo en P02 y radio configurable; la orientación lineal es configurable en grados en espacio normalizado, no ángulo global. El usuario selecciona una figura cerrada visible y editable, ajusta P02 y hace clic dentro de la composición para aplicar el estilo a esa selección (no al objeto bajo el cursor). Se reutilizan patches de apariencia; no se cambia la geometría ni se añaden dependencias. T01 reconoce alpha de ambos colores; no es hit-test de transparencia local. T21 evita duplicar un estilo idéntico. El visor SVG genera definiciones por entidad. Gradientes de trazo, stops interiores, edición directa de gizmos, picker libre y exportación PNG pendientes; el exportador rechaza gradientes explícitamente. Formato 6, lectura de esquemas 1–5 compatibles, rechazo de gradientes en versiones anteriores. No hay nuevo diseño de interfaz; seis colores provisionales, incluyendo transparente, en P02.

Evidencia: `python scripts/verificar.py` sin flags: 174/174 Node (7 nuevas pruebas: parámetros, alpha, casos inválidos, objetivo, CSS/hit, gesto simulado, transpilación y permiso HTTP); `python scripts/test-validation.py`: 4/4. Cuatro pruebas Rust nuevas escritas: patch/identidad, rechazo atómico, roundtrip JSON/versión anterior y rechazo PNG. No ejecutadas por ausencia de rustc/Cargo. Sin typecheck integral, navegador real ni prueba de persistencia nativa. Se corrige además una expectativa de migración obsoleta en el test de flush-io. Inventario 169/337 (50.15 %), V04 15/27 (55.56 %), 34 handlers con código inicial; A01–V04 abiertos. Siguiente v0.0.41 Eyedropper T20, sin ampliar el roadmap.

### v0.0.41 · Eyedropper T20 (V04)

Nueva ruta `apps/editor/src/tools/T20-eyedropper.ts`. Muestreo de propiedades de la proyección vectorial del contexto actual, de atrás hacia delante en orden inverso de pintado (último visible primero), con trazo sobre relleno; coordenadas locales por inversa afín. Admite rectángulos, paths (consulta SVG), contornos de ancho variable para color, fuentes bloqueadas y modo de lectura; ignora ocultos, opacidad de objeto cero y muestras con alpha cero. Sin escritura, sin cambio de selección, revisión o historial. No muestrea fondo, bitmaps, píxel compuesto ni mezcla de capas. RGBA fuente (no multiplica por opacidad de objeto); gradientes lineales/radiales de dos stops interpolados por componentes en caja normalizada, Pad/Repeat/Reflect. No promete igualdad exacta con el píxel renderizado.

P02 guarda una muestra temporal y muestra su hexadecimal RGBA. Color activa Muestreado en T13 Línea, T19 Relleno y T22 Trazo; Apariencia copia además grosor (0.1–100), extremos y unión del trazo sólido uniforme a P02, o el gradiente de relleno completo a T21 Fuente Muestreada. Editar los parámetros del gradiente vuelve a Fuente Configurada; modificar grosor y demás opciones de T22 conserva el color muestreado. Restablecer T20 limpia la muestra y vuelve a las fuentes por defecto solo donde se seguía usando la muestra. No copia la apariencia integral, opacidad de entidad, perfil de ancho, composición ni estilo de fuentes raster. Otras herramientas de dibujo todavía usan sus colores anteriores; P07 compartido pendiente. No se admite preview temporal ni operación ocupada. Los comandos de aplicación existentes VEC-001/VEC-016/APP-002/APP-004 mantienen permisos e historial; no se añade un comando documental para el muestreo. Esquema 6 y dependencias sin cambios, sin redistribución del editor.

Evidencia: `python scripts/verificar.py` sin flags: 183/183 Node (9 nuevas pruebas T20, incluidas transferencia P02 y viewport simulado); `python scripts/test-validation.py`: 4/4. Pruebas T20 reejecutadas tras ajustar la edición de opciones y el reset. No se ejecutó Rust (rustc/Cargo ausentes), navegador real ni typecheck integral; no se añadieron pruebas Rust porque el muestreo vive en sesión TS. 170/337 (50.45 %), V04 16/27 (59.26 %), 34 handlers iniciales. A01–V04 abiertos. Próxima v0.0.42 Color & Swatches P07, sin ampliación de alcance.

### v0.0.42 · Color & Swatches P07 (V04)

Nueva ruta `apps/editor/src/panels/P07-color-swatches.tsx`. P07 disponible mediante Draw/Paletas y Window/Colores y paletas; no se abre por defecto. Reutiliza el inspector y los estilos existentes; controles nuevos confinados a P07. Workspace posee el estado de sesión de los colores de relleno y trazo. RGB/HSV, selector RGB nativo, hex de 6/8 dígitos, alfa y 24 muestras nombradas como máximo, con selección, renombrado y eliminación. Los valores se copian; elegir una muestra no modifica el documento ni las muestras guardadas en memoria. P02 enlaza los colores para T09/T10/T11/T14/T15/T16 y los modos Paleta de T13/T19/T22. El pincel vectorial usa el color de tinta del trazo para su silueta rellena. T21 puede usar los dos colores de P07 como extremos, conservando los modos anteriores y la muestra de gradiente. T20 actualiza el canal de origen en P07 y conserva sus opciones de transferencia previas en P02. Un gesto toma las opciones de dibujo al inicio; los estilos se materializan mediante los comandos existentes. Sin nuevos handlers ni cambios de formato (esquema 6).

Decisiones provisionales: paleta compartida por sesión del editor, no por archivo; 24 muestras de copia, no vinculadas, no persistentes al recargar. sRGB RGBA (sin gestión de perfiles); dos stops, no editor avanzado de stops. Las herramientas T13/T19/T22 mantienen sus opciones manuales y de muestreo; elegir un color en P07 activa Paleta en las correspondientes al canal. La previsualización de figuras conserva la guía de contorno del borrador anterior. No se modifica la distribución predeterminada. No se afirma equivalencia completa con Illustrator ni Flash.

Evidencia: `python scripts/verificar.py` sin flags: 190/190 Node; `python scripts/test-validation.py`: 4/4. Siete pruebas P07: hex/alfa, RGB/HSV, muestras acotadas, dock optativo, P02, figuras/Pluma, lápiz/pincel/gradiente. Sin Rust/Cargo en entorno, navegador real ni typecheck integral; no se escriben pruebas Rust nuevas. Inventario 171/337 (50.74 %), V04 17/27 (62.96 %), 34 handlers iniciales. A01–V04 siguen abiertos. Próxima v0.0.43 Brush Library P08, sin ampliación de alcance.

### v0.0.43 · Brush Library P08 (V04)

Nueva ruta `apps/editor/src/panels/P08-brushes.tsx`. Panel optativo desde Window/Pinceles y Draw/Pinceles; no se altera el layout predeterminado. Cinco presets incorporados (lápiz fino, lápiz suave, pincel uniforme, pincel con presión y pincel grueso). El botón de preset aplica tamaño, suavizado, simplificación y presión cuando corresponde a T11; selecciona T10/T11 y mantiene el color independiente de P07. P02 valida y captura ajustes vectoriales vigentes; una configuración Raster no puede guardarse como preset vectorial. Las miniaturas se calculan con pencilDraft/brushDraft sobre muestras fijas, con ancho visual limitado a 26. No se modifican dibujos existentes ni historial; los gestos siguen usando VEC-001.

Biblioteca de sesión de hasta 24 presets propios; exportación de un preset a texto JSON copiable, importación mediante pegado explícito, borrado de entradas propias. Formato `loosh-brush-preset` versión 1, máximo 2048 caracteres de entrada, nombres no vacíos de hasta 48 caracteres, rangos de T10/T11, presión booleana y desactivada en lápiz. Importar no aplica automáticamente. No se guardan colores en presets, no se crean activos documentales ni se implementa APP-014. Sin cambios de esquema (6) ni dependencias. Raster, dureza, espaciado configurable, textura, jitter y persistencia automática pendientes (V04/V07); perfiles iniciales y límites provisionales.

Evidencia: `python scripts/verificar.py`: 197/197 Node; `python scripts/test-validation.py`: 4/4. Siete pruebas P08: presets, JSON, biblioteca acotada, layout optativo, P02/color, miniaturas derivadas y captura/importación sin aplicar. No se ejecutó Rust/Cargo (ausentes), navegador real ni typecheck integral; no hay pruebas Rust nuevas. Inventario 172/337 (51.04 %), V04 18/27 (66.67 %), 34 handlers iniciales. A01–V04 abiertos. Próxima v0.0.44 Drawing Layers P04.

### v0.0.44 · Drawing Layers P04 (V04)

Dos rutas originales: `engine/crates/flush-document/src/art_layers.rs` y `apps/editor/src/panels/P04-drawing-layers.tsx`. Modelo Rust experimental independiente del documento de escena: cuatro superficies Underlay, ColorArt, LineArt y Overlay, con visibilidad y bloqueo, superficie activa y referencia de relleno independientes. Referencias tipadas de geometría y raster, pertenencia única dentro de un conjunto, inserción, eliminación y transferencia con validación previa de ambas superficies; límite provisional 100000 referencias. El propietario externo deberá resolver la existencia de las referencias. Orden provisional inferior a superior Underlay/ColorArt/LineArt/Overlay; intercambio de las dos centrales si ambas visibles y desbloqueadas; extremos fijos. Referencia visible puede estar bloqueada; seleccionar una superficie no desbloquea ni muestra su contenido automáticamente.

P04 optativo desde Window → Superficies de dibujo; estado de preparación local al panel, separado por montaje de pestaña de documento. No se añade al layout por defecto ni se alteran los objetos de escena. P04 permite probar selección, visibilidad, bloqueo, intercambio de orden y referencia de relleno, pero no modifica el lienzo, no comparte estado con Rust, no ejecuta HIE-012 ni asigna geometría real. Sin cambios de esquema (6) ni dependencias. Pendientes: propietario Drawing y referencias válidas, integración transaccional y persistencia, proyección y render, enrutamiento de gestos y relleno entre superficies. El orden permitido y los valores iniciales son decisiones experimentales, no aprobación de una nueva arquitectura. No confundir estas superficies con las capas de escena.

Evidencia: `python scripts/verificar.py`: 203/203 Node; `python scripts/test-validation.py`: 4/4. Seis pruebas P04 (estado, selección, visibilidad/bloqueo, orden, dock y aislamiento; comprobación estructural del módulo Rust). Cinco pruebas Rust escritas en art_layers.rs, no ejecutadas por falta de rustc/Cargo; tampoco navegador real ni typecheck integral. Inventario 174/337 (51.63 %), V04 20/27 (74.07 %), 34 handlers iniciales sin cambio. A01–V04 abiertos. Próxima v0.0.45 Vector Text T17.

### v0.0.45 · Vector Text T17 (V04)

Dos rutas originales: `engine/crates/flush-geometry/src/text.rs` y `apps/editor/src/tools/T17-text.ts`. Núcleo Rust puro para componer una línea horizontal de glifos cúbicos ya posicionados, en orden visual y coordenadas y-down. El adaptador externo aporta avances no negativos, offsets, contornos cerrados y unidades por em; se aplica escala y alineación izquierda/centro/derecha según avance, no caja de tinta. Los huecos se conservan mediante orientación NonZero; los espacios pueden avanzar sin contornos. `TextOutline::to_path` requiere exactamente un par de IDs de vértice/segmento por ancla, valida el VectorPath resultante y no asigna IDs ni modifica documento. Límites: 1024 glifos, 1024 contornos, 16384 segmentos y coordenadas finitas acotadas. No es un parser de fuentes, ni realiza shaping, ni resuelve caracteres a glifos. No hay fuentes empaquetadas. Las pruebas Rust usan glifos sintéticos.

T17: entrada de borrador en P02 (una línea, máximo 1024 unidades UTF-16), fuente de vista previa Segoe UI/Arial/Serif, tamaño 1–200 px, alineación y color RGBA de relleno de P07. Se toma una instantánea de las opciones al clicar dentro del lienzo y se proyecta texto SVG local; nuevo clic reemplaza la vista previa. Esc, cambio de herramienta, escena, capa o revisión eliminan el borrador. Durante IME no se toma una nueva instantánea; no se interceptan teclas en composición. No se crea un objeto, no se ejecuta comando documental, no se guarda el borrador ni se conecta a las curvas Rust. El navegador decide tipografía/fallback; no se garantiza coincidencia con un futuro shaping nativo. No se modifican layouts ni formato de persistencia (6). Decisiones experimentales: una línea, tres familias de vista previa, captura por clic y separación del adaptador de fuentes. Pendientes: discovery de fuentes y licencia, UTF-8/graphemes/bidi/OpenType, tracking/leading, edición de texto persistente, APP-011/012/013/016, conversión explícita en documento y render determinista. No declarar T17 aceptado.

Evidencia: `python scripts/verificar.py`: 210/210 Node; `python scripts/test-validation.py`: 4/4. Siete pruebas Node nuevas: Unicode/validación, ubicación, cancelación, aislamiento documental, IME y paleta P02, integración estructural. Cinco pruebas Rust escritas (alineación, huecos y controles, IDs, errores y límites), no ejecutadas por ausencia de rustc/Cargo. No se comprobó navegador real ni typecheck integral. Inventario 176/337 (52.23 %), V04 22/27 (81.48 %); 34 handlers iniciales sin cambio. Próxima v0.0.46 SVG Interoperability; quedan abiertas las puertas de aceptación A00–V04.

### v0.0.46 · SVG Interoperability (V04)

Se incorporan las dos rutas de intercambio previstas: `flush-io/src/svg.rs` y `flush-export/src/svg.rs`. Modelo de transferencia estático separado `flush-geometry::interchange::VectorArtwork`, sin propietario documental, con paths, estilo sólido, opacidad, matriz, orden y viewport. Lector estricto limitado a paths M/L/H/V/C/Q/Z, rectángulos sin radios, líneas, polígonos y polilíneas. Normaliza líneas y cuadráticas a Bézier cúbicas, conserva contornos abiertos/cerrados y huecos, reglas de relleno, extremos/uniones y matrices; asigna IDs nuevos desde un rango reservado por el llamador. No procesa XML general, entidades, contenido activo, CSS ni recursos externos. Rechazo de atributos/elementos no soportados, 4 MiB, 1024 objetos y 16384 segmentos agregados. Escritor de paths M/C/Z, reporta cuantización RGB por objeto; rechaza gradientes y datos inválidos. Exportar el DTO no es exportar un documento ni hornear efectos. CLI `svg_roundtrip` usa los módulos públicos, rechaza pérdidas y no sobrescribe el destino. Subconjunto exacto en `docs/SVG_SUBSET.md`. Fixture `fixtures/svg/v04-subset.svg`, copiada al workspace aislado, y suite directa Rust `svg_roundtrip.rs`.

No hay EXP-004, importación transaccional ni conexión al editor; tampoco arcos, grupos, gradientes/máscaras, texto, perfiles variables o importación SVG general. Sin cambio de esquema 6, layout, paquetes externos ni handlers (34). V16 ampliará interoperabilidad y V04 sigue abierto. `python scripts/verificar.py` sin flags: 213/213 Node (tres comprobaciones estructurales, no ejecución del códec), `python scripts/test-validation.py`: 4/4 Python, incluida copia de fixture. Diez pruebas Rust escritas, no ejecutadas: rustc/Cargo ausentes. No se certifica roundtrip real, navegador, typecheck integral o rendimiento. Inventario 178/337 (52.82 %), V04 24/27 (88.89 %). Rutas V04 restantes: palette.rs, v04-hebilla.md, hebilla.rs. Siguiente v0.0.47 Vector Rendering, sin ampliar el roadmap.

### v0.0.47 · Vector Rendering (V04)

El exportador EXP-002 de secuencias PNG consume ahora `GeometryRow.topology` y `width_profile` directamente, sin reinterpretar el SVG del viewport. `DrawRow` y `raster_scene` conservan el orden de rectángulos y trazados, la evaluación temporal de la proyección, las transformaciones afines, el fondo transparente y la composición normal source-over. El rasterizador de referencia `flush-export/src/vector.rs` aplana cúbicas adaptativamente (tolerancia objetivo 0.125 píxeles en espacio de salida mediante cota de escala); usa cuatro muestras por píxel de trazado, reglas NonZero/EvenOdd, extremos planos/redondos/cuadrados y uniones aproximadas de polilínea redondas/bisel/inglete con límite 4. Los perfiles T23 se rasterizan mediante la silueta derivada `width_outline`. Relleno lineal/radial de dos colores RGBA en caja local, Pad/Repeat/Reflect; se aplica también a rectángulos. Los rectángulos conservan la cobertura anterior de centro de píxel, sin AA. Los trazados se promedian en premultiplicado antes de componer por objeto; no es multisampling global ni coincidencia garantizada con el SVG del navegador. Los valores de color siguen el muestreo sRGB de T20, no gestión de color avanzada.

Límites provisionales: 2048 filas, 16,777,216 píxeles, 16384 aristas aplanadas por trazado, presupuesto de trabajo compartido 134,217,728 unidades ponderadas por aristas/muestras. Se rechazan relleno de contornos abiertos, gradientes de trazo, blend no normal, matrices singulares y errores de precisión/presupuesto; bisel en rectángulos sigue no soportado. La salida es CPU de referencia de coste proporcional a píxeles de la caja por aristas, no backend de producción; puede rechazar escenas grandes. `write_scene_sequence` usa la ruta anterior de limpieza de archivos creados y marcador COMPLETE, sin sobrescribir directorios. Sin cambio de esquema 6, layout, dependencias externas ni handlers (34). Las dos rutas nuevas (módulo y suite de raster) son auxiliares, no están en las 337 rutas originales. Inventario 178/337 (52.82 %), V04 24/27 (88.89 %).

Evidencia: `python scripts/verificar.py` sin flags: 215/215 Node (dos comprobaciones estructurales nuevas, no ejecución del rasterizador); `python scripts/test-validation.py`: 4/4 Python. Siete pruebas Rust nuevas en `tests/vector_raster.rs` y una prueba de gradiente de rectángulos actualizada; no ejecutadas (rustc/Cargo ausentes). Sin validación de compilación nativa, PNG real, navegador, typecheck integral o rendimiento. Usar documentos de prueba. Siguiente v0.0.48 V04 Consolidation; pendientes `palette.rs`, `v04-hebilla.md`, `hebilla.rs` y aceptación funcional.

### v0.0.48 · V04 Consolidation

Se incorporan las tres rutas restantes de V04: `flush-assets/src/palette.rs`, `flush-engine/tests/hebilla.rs` y `tests/aceptacion/v04-hebilla.md`. El modelo aislado de paleta usa `SwatchId` opaco, nombres, RGBA validado, fuentes directas o vinculadas y resolución bajo demanda. Editar una muestra afecta a todas las referencias resueltas en esa paleta; desvincular copia explícitamente el color. El borrado rechaza referencias proporcionadas por el propietario, no descubre vínculos documentales. Se prohíbe reutilizar IDs retirados durante la vida de la paleta; límite provisional de 4096 IDs totales, incluidos retirados. No hay persistencia, catálogo multipaleta, APP-007/008/009/015 ni integración P07/documento; no se altera `Paint` o esquema 6.

La prueba vertical de la hebilla usa dos rectángulos cerrados de 48×48 y 16×16 en un proyecto temporal 64×64. Diferencia booleana aislada, área 2048, dos anillos y un hueco; materialización con IDs reservados y creación de entidad de fixture mediante API documental (no VEC-012). APP-001 recolorea con undo/redo y conserva topología; consulta de geometría verifica el resultado. El test wire guarda y reabre la escena, compara huella e identidad, comprueba píxeles interior/hueco/exterior en RGBA, exporta PNG por EXP-002 y comprueba firma, dimensiones, COMPLETE y archivo original intacto. No decodifica los píxeles del PNG. La prueba sin wire se incluye en `--core`; la prueba completa en el validador aislado de Cargo. Ver `tests/aceptacion/v04-hebilla.md` para pasos, resultados esperados y aceptación manual pendiente.

Evidencia: 217/217 Node (dos comprobaciones estructurales nuevas, no ejecución de Rust); 4/4 Python. Seis pruebas Rust escritas (cuatro de paleta, dos de hebilla), no ejecutadas por ausencia de rustc/Cargo. No se certifican compilación, render real, navegador, typecheck integral ni paridad comercial. Sin nuevos handlers (34), cambios de esquema, dependencias externas o layout. Cobertura 181/337 (53.71 %), V04 27/27 (100 % de rutas). **V04 funcional permanece abierto**: VEC-012, robustez geométrica, Merge Drawing, paletas documentales, fuentes/texto, art layers, SVG integrado, validación de raster y aceptación nativa/visual. Las propuestas adicionales de Illustrator no se incorporan al roadmap. Siguiente entrega prevista v0.0.49: V05, modelo de exposiciones y dibujos; avanzar de forma incremental no equivale a certificar V04.

### v0.0.49 · Exposure Engine (V05 inicial)

Nueva ruta `engine/crates/flush-animation/src/exposure.rs`, exportada por el crate. Modelo aislado de `ExposureTrack` con TrackId, EntityId, ElementId y cuadrícula fija de composición. Intervalos ordenados `[start,end)` en índices de frame base 0, ExposureId estable y contenido DrawingId o Blank explícito. Gap representa ausencia de intervalo; ambos tipos de vacío se distinguen, y su proyección transparente aún no está conectada. `ExposureGrid` normaliza FPS racionales y permite convertir límites a `Time` reducido y consultar subframes por floor exacto; seek sin recorrer frames previos mediante búsqueda binaria. El modelo usa índices en memoria, no introduce todavía representación persistente ni migración. Retiming pendiente de decidir explícitamente por segundos o frames.

`insert` rechaza solapamientos y duplicados activos; `set_content` sustituye o limpia explícitamente conservando ID/rango; `resize_end` extiende o acorta sin ripple; `split` conserva ID izquierdo y requiere ID derecho nuevo reservado por el propietario; `remove` deja un gap. No hay sobrescritura ni fusión implícita. Las validaciones preceden a la mutación; no son transacciones del documento ni undo/redo. El propietario suministra `DrawingScope` (ElementId y conjunto de DrawingId); se comprueba pertenencia al insertar/sustituir y se puede revalidar ante cambios de colección. La autenticidad del catálogo, unicidad global, no reutilización de IDs retirados y cambios atómicos entre entidades quedan a cargo del futuro documento. Límites provisionales: 4096 intervalos por track, 10^9 frames, cota conservadora frames × denominador de FPS <= MAX_TIME_PART. Sin nuevos handlers (34), dependencias, esquema, persistencia, cambios de interfaz ni alteraciones en tracks continuos. DRW-005/006/007/008 aún no registrados. V04 conserva aceptación abierta.

Evidencia: `python scripts/verificar.py` sin flags, 219/219 Node (dos comprobaciones estructurales nuevas, no ejecución Rust); `python scripts/test-validation.py`, 4/4 Python. Ocho pruebas Rust unitarias escritas y accesibles mediante `--core` y `cargo test -p flush-animation`, no ejecutadas por ausencia de rustc/Cargo. Incluyen holds, blank/gap, límites, seek racional, rechazo atómico, pertenencia, split, resize, eliminación, presupuesto y tracks independientes. No se certifica compilación nativa ni navegador/typecheck. Inventario 182/337 (54.01 %), V05 1/8 (12.5 %), V04 27/27. Siguiente v0.0.50: Drawing Engine, identidad de Element y Drawing compartido. X-Sheet, sustituciones, onion skin, persistencia y prueba de pelota siguen pendientes.

### v0.0.50 · Drawing Engine (V05)

Nueva ruta `engine/crates/flush-document/src/drawings.rs`: modelo en memoria `Element` (colección nombrada con ElementId) y `Drawing` (DrawingId, nombre, ArtLayers). La colección es propietaria del índice de dibujos activos y entrega `DrawingScope` prestado directamente a `ExposureTrack` de v0.0.49. `resolve_frame` devuelve un dibujo prestado, vacío explícito o gap; rechaza un track de otro Element y una referencia inexistente. Varias entidades/tracks pueden consultar el mismo Drawing sin copiar geometría; renombrar no cambia IDs ni exposiciones. Crear inicializa las cuatro superficies; la sustitución de superficies valida referencias a geometrías y assets raster aportados por el propietario y excluye geometrías compartidas entre dibujos del mismo Element. Los assets raster se tratan como referencias de recursos existentes, no buffers editables.

Duplicar requiere ID nuevo y un mapa exacto uno-a-uno de GeometryId fuente a destino; conserva orden, visibilidad, bloqueos, superficie activa y referencia de fill, sin alterar la fuente. El llamador prepara copias geométricas independientes y sus IDs internos (vértices/segmentos); este módulo no clona los datos de geometría ni asigna IDs globales. Eliminar rechaza referencias en los ExposureTrack del mismo Element suministrados por el propietario, sin generar vacíos o eliminar recursos externos implícitamente; la lista completa de tracks y los catálogos auténticos son responsabilidad del futuro documento. Se impide reutilizar DrawingId retirados en la vida de un Element. Límite provisional 4096 identidades por Element, incluidas retiradas, nombres no vacíos de hasta 1024 bytes; los nombres no son claves únicas. La validación y sustitución de superficies son APIs de propietario, no comandos de edición ni garantía de permisos globales. Sin cambios de esquema 6, dependencias, interfaz o handlers (34). El modelo aún no está incorporado a ProjectSnapshot ni a la evaluación/render de escena; DRW-001–008, undo/redo, duplicación real de recursos, persistencia, P11/P13 y onion skin pendientes. V04 conserva aceptación abierta.

Evidencia: `python scripts/verificar.py` sin flags: 221/221 Node (dos comprobaciones estructurales nuevas, no ejecución Rust); `python scripts/test-validation.py`: 4/4 Python. Ocho pruebas Rust unitarias escritas en drawings.rs, incluidas en `--core` y `cargo test -p flush-document`, sin ejecutar por ausencia de rustc/Cargo. Casos: identidad y retiro, dos tracks comparten el mismo dibujo, blank/gap, pertenencia, referencias de arte, remap y copia de metadatos, rechazo atómico, eliminación protegida y presupuesto. Sin validación nativa, navegador ni typecheck integral. Inventario 183/337 (54.30 %), V05 2/8 (25 %), V04 27/27. Siguiente v0.0.51: DRW Commands, comenzando la conexión documental transaccional; no declarar V05 aceptado.

### v0.0.51 · DRW Commands (V05 experimental)

Nueva ruta `engine/crates/flush-commands/src/drw.rs` y pruebas en `engine/crates/flush-commands/tests/drw.rs`. `DrawingSession` posee un Element y todos los tracks que el propietario le adjunta, con catálogos de recursos preaprovisionados e inmutables. `DrawingEdit` delega DRW-001 crear, 002 duplicar por remap, 003 eliminar, 004 renombrar, 005 asignar exposición, 006 extender/acortar, 007 dividir, 008 limpiar a Blank explícito, 009 sustituir. La sesión reutiliza Access y Context del dispatcher; las operaciones sobre dibujos requieren Object y sobre exposiciones Timeline. Revisión esperada y permisos verificados; cada edición se prepara sobre una copia y se valida antes de publicar. No hay cambios de estado ni consumo de IDs ante error. No-op no incrementa revisión. Se rechazan tracks de otro Element, grids distintos, IDs activos duplicados entre tracks y referencias inexistentes. Eliminar revisa todos los tracks adjuntos; los externos siguen siendo responsabilidad del propietario.

Historial experimental de snapshots con 32 pasos reversibles, revision monotónica y truncamiento de redo al ramificar. Los IDs de dibujos y exposiciones introducidos durante la sesión no se reutilizan tras undo o ramificación; no es un asignador global. Límites provisionales: 64 tracks, 16384 intervalos totales, 16384 referencias de arte y 16384 IDs por registro de sesión. El catálogo de geometrías debe contener copias independientes preparadas por el propietario; no se realiza clonación ni asignación global de recursos. Los tracks y recursos no se crean desde la sesión. DRW-010/011, eliminación de intervalos a gap mediante comando, permisos de capas de escena y persistencia siguen pendientes. No se conecta todavía a ProjectSnapshot, Dispatcher, wire ni historial global; los 9 comandos experimentales no se suman a los 34 handlers registrados. Sin cambios al esquema 6 ni a la interfaz.

Evidencia: `python scripts/verificar.py` sin flags: 223/223 Node (dos nuevas comprobaciones estáticas); `python scripts/test-validation.py`: 4/4 Python. Nueve pruebas Rust escritas en tests/drw.rs, incluidas en --core y `cargo test -p flush-commands --test drw`; no ejecutadas por ausencia de rustc/Cargo. Casos: creación/renombrado/eliminación reversible, referencias compartidas, split/resize/sustitución/blank, rechazo atómico, permisos/revisión/no-op, ramificación e IDs, duplicación por remap, duplicados al adjuntar y retención de historial. Navegador, typecheck integral y aceptación nativa pendientes. Inventario 184/337 (54.60 %), V05 3/8 (37.5 %), V04 27/27 con aceptación abierta. Siguiente v0.0.52: X-Sheet, con conexión real al documento aún pendiente.

### Comparación de alcance vectorial (propuesta, no ampliación aprobada)

Referencia: Illustrator de escritorio (https://helpx.adobe.com/illustrator/desktop/get-started/learn-the-basics/illustrator-tools-reference.html; https://helpx.adobe.com/illustrator/using/artwork-essentials.html) y Flash CS6 (https://www.oreilly.com/library/view/flash-cs6-the/9781449330453/ch05.html). Loosh comparte familias de herramientas de selección, dibujo, transformación, formas, fill y edición de curvas; la madurez no es equivalente. V04 prevé gradientes, paletas, pinceles, ancho local, texto y SVG subset. Falta consolidar la interacción tipo Merge Drawing, vincular booleanas VEC-012 con documento/editor y completar el cierre de huecos y recorte de siluetas. Prioridades propuestas adicionales: Shape Builder, offset, expand stroke, simplificación avanzada, unir/cerrar paths, clipping, booleanas no destructivas, blend, repetición, pinceles artísticos/patrón, múltiples apariencias, envolventes, vectorización bitmap, mallas de gradiente y tipografía avanzada. No se incorporan como requisitos aprobados ni se estima un porcentaje de paridad comercial.

---

### v0.0.52 · X-Sheet (V05, muestra offline)

Nueva ruta `apps/editor/src/panels/P11-x-sheet.tsx`. Sustituye el marcador de la pestaña existente P11 en modo offline por una tabla vertical de 24 filas paginadas, con tres columnas de prueba (Cabeza, Ojos, Boca) y catálogos fijos de nombres. Los intervalos locales tienen IDs numéricos, índices base 0 y rango semiabierto `[start,end)`; la interfaz muestra frames base 1. La celda inicial muestra nombre de dibujo o × para vacío explícito, las continuaciones muestran │ y los huecos muestran ·. Selección por clic, Shift+clic para rango de una columna, y playhead compartido con P10/P12 mediante `Workspace.currentTime/changeTime`. La hoja se mantiene al alternar pestañas en la misma escena; se reinicia al cambiar de escena/documento, cambiar duración o recargar. No cambia el layout por defecto ni el formato de persistencia.

Operaciones locales: asignar dibujo/vacío a rango libre; sustituir o vaciar una exposición existente; ajustar su fin usando la exposición del ancla y el extremo superior del rango (sin ripple ni sobrescritura); dividir en el frame indicado, conservar el ID izquierdo y crear ID derecho; quitar intervalo para dejar un hueco; copiar intersección de intervalos con selección (incluye blancos y huecos), pegar con IDs nuevos en un rango libre de la misma columna. Copias son internas a P11 y no modifican el portapapeles del sistema. Las ediciones producen snapshots inmutables con 32 pasos de undo/redo y truncamiento de rama; rechazo/no-op no modifica historial ni consume IDs. Presupuesto provisional de 4096 intervalos por columna y 16384 IDs de sesión. Tres columnas fijas, sin arrastre de rangos, multi-columna, ripple, catálogo real, miniaturas ni vinculación al lienzo. La hoja local no llama a DrawingSession Rust, Dispatcher, wire, guardado ni historial global; P11 nativo muestra una advertencia de indisponibilidad. El mecanismo es una maqueta funcional de edición temporal, no un segundo modelo documental autorizado. No añade handlers registrados (34), dependencias ni cambios al esquema 6. P13, onion skin, integración documental y prueba de pelota siguen pendientes.

Evidencia: `npm run test:xsheet` 8/8; `python scripts/verificar.py` sin flags 231/231 Node (incluye las ocho de P11); `python scripts/test-validation.py` 4/4 Python. Se prueban semántica de intervalos, límites, rechazos atómicos, identidad, split/resize, blank/gap, copia/pegado, historial y selección/seek con componente simulado; la conexión Workspace se comprueba por transpilación y aserciones estructurales. Se intentó smoke en Chromium headless con servidor local: navegación bloqueada por `ERR_BLOCKED_BY_ADMINISTRATOR`; no se certifica interacción real. Sin compilación Rust/Cargo (no disponibles) ni typecheck integral. Inventario 185/337 (54.90 %), V05 4/8 (50 %), V04 27/27 con aceptación abierta. Siguiente prevista v0.0.53: Drawing Substitutions P13, sin ampliar alcance.

## 06  /  Roadmap y puertas de aceptación

Plan de 20 entregas acordado desde v0.0.4: 20 entregadas; aceptación nativa pendiente. Las microversiones no equivalen a los hitos verticales de producto.

| Próxima versión | Alcance previsto | Hito |
| --- | --- | --- |
| v0.0.24 | Validador escalonado y rutas V01 de aceptación (entregado; pruebas nativas pendientes). | A01–V03 |
| v0.0.25 | Modelo de trazados authored aislado (entregado; Rust pendiente). | V04 |
| v0.0.26 | Bézier Engine: cálculo y aproximación adaptativa (entregado; Rust pendiente). | V04 |
| v0.0.27 | T09 Pen Tool: integración inicial y persistencia de paths (entregado; validación nativa pendiente). | V04 |
| v0.0.28 | Direct Selection inicial: anclas, tangentes y subdivisión (entregado; Rust y navegador pendientes). | V02/V04 |
| v0.0.29 | Parametric Shapes (entregado; Rust y navegador pendientes). | V04 |
| v0.0.30 | Pencil & Brush (entregado; smoke Rust y gestos reales pendientes). | V04 |
| v0.0.31 | Curve Intersections: candidatos y división de pares (entregado; Rust pendiente). | V04 |
| v0.0.32 | Region Engine: mapa planar poligonal experimental y clasificación de caras (entregado; Rust pendiente). | V04 |
| v0.0.33 | Boolean Operations: resultados derivados y conversión poligonal (entregado; Rust pendiente). | V04 |
| v0.0.34 | T19 Fill Tool: VEC-016, materialización de cara y patch reversible (entregado; Rust y navegador pendientes). | V04 |
| v0.0.35 | Knife Tool T18: corte recto en trazado abierto (entregado; Rust y navegador pendientes). | V04 |
| v0.0.36 | Vector Eraser T12: estampación circular sobre línea central (entregado; Rust y navegador pendientes). | V04 |
| v0.0.37 | Line Tool T13: segmentos, restricción angular y snapping a guías/cuadrícula (entregado; validación nativa pendiente). | V04 |
| v0.0.38 | Stroke Engine T22: color, grosor, extremos y uniones mediante APP-002 (entregado; validación nativa pendiente). | V04 |
| v0.0.39 | Variable Width T23: perfil persistente en segmento recto abierto (entregado; Rust pendiente). | V04 |
| v0.0.40 | Gradient Engine T21, APP-004 relleno lineal/radial (entregado; Rust y navegador pendientes). | V04 |
| v0.0.41 | Eyedropper T20: muestreo de propiedades y transferencia de color/estilo (entregado; navegador y nativo pendientes). | V04 |
| v0.0.42 | Color & Swatches P07: colores activos, muestras de sesión, integración inicial (entregado; navegador y nativo pendientes). | V04 |
| v0.0.43 | Brush Library P08: presets vectoriales, miniaturas y JSON de sesión (entregado; navegador y nativo pendientes). | V04 |

| v0.0.44 | Drawing Layers P04: modelo aislado y panel de preparación; HIE-012 y lienzo pendientes. | V04 |
| v0.0.45 | Vector Text T17: previsualización y composición aislada de glifos; APP-011/012/013/016 pendientes. | V04 |
| v0.0.46 | SVG Interoperability: códecs aislados, fixture, CLI y reporte de pérdidas; Rust y conexión documental pendientes. | V04 |
| v0.0.47 | Vector Rendering: raster CPU de referencia, proyección mixta y PNG experimental; Rust pendiente. | V04 |
| v0.0.48 | V04 Consolidation: paletas aisladas, hebilla y protocolo de aceptación; 27/27 rutas, aceptación abierta. | V04 |
| v0.0.49 | Exposure Engine: intervalos y seek racional aislados; Rust pendiente. | V05 |
| v0.0.50 | Drawing Engine: colección Element y dibujos compartidos; catálogo prestado y referencias de arte (entregado; Rust pendiente). | V05 |
| v0.0.51 | DRW Commands: sesión aislada reversible, 9 operaciones experimentales; Rust e integración global pendientes. | V05 |
| v0.0.52 | X-Sheet P11: muestra editable de intervalos y playhead compartido (entregada; enlace nativo pendiente). | V05 |
| v0.0.53 | Drawing Substitutions P13 (previsto). | V05 |

### Puertas que todavía no están cerradas

A00: revisión y aprobación de alcance, contratos y ADR críticos. A01: ejecutar hosts, medir en hardware real, verificar PNG Rust, seleccionar backend y fallback. V01: crear rectángulo, seleccionar/mover, undo/redo, guardar y reabrir desde el editor; código de guardado/reapertura por host incorporado, falta validación nativa del flujo completo y selector de archivos. V02: jerarquía inicial escrita, falta validación nativa y completar herramientas/edición de capas. V03: integración P10/P12, playback y PNG escritos; falta compilación, fixture, pruebas nativas y aceptación de dos claves; no declarar completados. V04: inventario 27/27, prueba de hebilla escrita no ejecutada, integraciones y aceptación completas pendientes. V05: 4/8, exposición, dibujos y comandos experimentales conectados en memoria; P11 muestra editable; conexión con documento, dispatcher global, P13, onion skin y pelota pendientes.

### Horizonte posterior a v0.0.23

V04 Dibujo · V05 Tradicional · V06 Símbolos · V07 Raster · V08 Cut-out · V09 Rig avanzado · V10 Composición · V11 Procedural · V12 Producción audiovisual · V13 Interactivo · V14 Runtime · V15 Extensiones · V16 Interoperabilidad · V17 Beta · V18 1.0. Sin fechas prometidas; cada hito conserva la aceptación de la especificación.


---

## 07  /  Operación y actualización

### Reproducir las comprobaciones

Desde CMD, con Node, Python y Rust instalados. La carpeta de trabajo local ha cambiado a loosh-animator. Los nombres internos flush-* todavía se conservan en el ZIP auditado; no se presupone un renombrado de crates ni formato de archivo.

```cmd
cd /d C:\Users\diext\loosh-animator && python scripts/verificar.py --core
```

Este comando pasó en Windows para v0.0.14; repetirlo en v0.0.51; aún no hay resultados del núcleo de v0.0.15–v0.0.51. Si falta test:core en package.json, ejecutar Python directamente. No requiere instalar paquetes npm ni resolver dependencias externas de Rust.

```cmd
cd /d C:\Users\diext\loosh-animator && python scripts/verificar.py --native
```

Pendiente: ejecuta además Cargo test de renderer/documento/egui/Slint y tres comparaciones PNG Rust; puede requerir red. No ejecuta los cuatro benchmarks de escritorio; consultar README de cada candidato. Para interfaz: npm run dev (offline).

### Validación adicional del bridge (Windows, Cargo requiere dependencias)

```cmd
cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe
```

Para el modo optativo de lectura de fixture, detener el servidor anterior y ejecutar `npm run dev -- --engine target/debug/examples/bridge_host.exe`; abrir `http://127.0.0.1:5173/?engine=1`. Para probar creación de rectángulos desde T14, arrancar explícitamente en escritura:

```cmd
npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write
```

Abrir `http://127.0.0.1:5173/?engine=write`, elegir T14, dibujar dos rectángulos; cambiar a T01 (V), seleccionar, arrastrar, probar multiselección y Undo/Redo. Verificar P01/P03/P24. Es una fixture local efímera y compartida; otros paneles siguen de muestra. No guardar ni abrir proyectos reales. Sin flag, editor offline sin motor. No exponer el servidor a otras redes.

### Persistencia real optativa (v0.0.19)

```cmd
cargo test -p flush-io && cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-persistence-native.mjs target/debug/examples/bridge_host.exe
```

Con host anterior detenido: `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write --new-project prueba.flush` (ruta inexistente). Abrir `?engine=write`, dibujar y guardar Ctrl+S. Detener servidor solo tras confirmación; reabrir con `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write --project prueba.flush`. Para recuperación separada: `cargo run -p flush-io --example recover -- prueba.flush.bak recuperado.flush`. Consultar README y ADR-0007; no usar documentos importantes antes de validar.

### Protocolo de mantenimiento del documento

En cada implementación nueva (y en cada solicitud de actualización), conservar historial y corte anterior; cotejar el ZIP o fuente nueva con el inventario; añadir versiones y rutas modificadas, nuevos módulos y funciones, pruebas realmente ejecutadas (con entorno y evidencia), pendientes y cambios de decisión; actualizar el roadmap, cobertura y estado de aceptación. No promover mocks, propuestas ni pruebas escritas a “validadas” sin evidencia. Guardar revisión incremental con fecha y versión. Usar la edición Markdown para control de cambios y Word para lectura.

Formato para futuras entradas: versión / fecha / hito / archivo o módulo / cambio / estado (mockup, código, validado parcial o validado) / prueba y resultado / límites / siguiente paso. Registrar commits como git commit -m "..." con versión y descripción específica. La actualización forma parte de cada nueva entrega. El documento maestro vigente es `docs/DEVELOPMENT_PROGRESS.md`; conservar los archivos Markdown y Word de la revisión 01 como cortes históricos, no como fuentes vigentes.

### Fuentes y trazabilidad

1. FLUSH_estructura_del_proyecto.md (337 rutas); FLUSH_Especificacion_Tecnica_v2.md (hitos y aceptación). 2. ZIP de v0.0.14 y README, package.json, Cargo.toml, scripts/verificar.py, resultados.csv y nombres de archivos; README histórico v0.0.1/v0.0.2 y entregas descritas en la conversación. 3. Captura flush_v009_preview.png de la entrega visual. 4. Salida CMD de --core aportada por el usuario, 27/11/2026. 5. ZIP loosh-animator.zip aportado por el usuario, fuentes de v0.0.15 y salida del verificador Node en entorno de entrega. No se repitió la compilación Rust en este entorno.

6. ZIP Loosh_Animator_0.0.15_Command_Engine.zip, código v0.0.16, resultados del verificador Node y comprobación HTTP de esta entrega. Sin compilación Rust.

7. ZIP Loosh_Animator_0.0.16_Engine_Bridge.zip, fuentes de v0.0.17, inventario cotejado en el directorio de entrega y salida de scripts/verificar.py sin flags. Pruebas nativas pendientes.

8. ZIP Loosh_Animator_0.0.17_First_Geometry.zip, fuentes v0.0.18, auditoría de 337 rutas, verificador Node y prueba Chromium aislada con proyección simulada. Sin resultados de Rust nativo nuevos.

9. ZIP Loosh_Animator_0.0.18_Selection_Movement.zip, código v0.0.19, auditoría de 337 rutas y salida del verificador Node. Rust, smoke nativo y pruebas físicas pendientes.

10. ZIP Loosh_Animator_0.0.19_Persistence.zip, fuentes de v0.0.20, inventario cotejado y verificador Node sin flags. Rust y aceptación visual pendientes.

11. ZIP Loosh_Animator_0.0.20_Nested_Editing.zip, fuentes v0.0.21, inventario de 337 rutas cotejado (136 presentes) y verificador Node sin flags (82/82). Pruebas Rust y wire escritas, no ejecutadas.

12. ZIP Loosh_Animator_0.0.21_Transformation_Engine.zip, fuentes v0.0.22, inventario cotejado (143 presentes), salida de verificador Node sin flags (87/87). Pruebas nativas escritas y no ejecutadas.

### Validación temporal adicional (Windows)

```cmd
cd /d C:\Users\diext\loosh-animator && python scripts/verificar.py --core && cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-animation-native.mjs target/debug/examples/bridge_host.exe
```

El smoke crea un documento temporal independiente, verifica claves y proyección a 1/2 segundo, undo/redo y reabre el archivo. No sustituye la prueba interactiva pendiente de v0.0.23.


13. ZIP Loosh_Animator_0.0.22_Timeline_Engine.zip, fuentes v0.0.23, 151/337 rutas verificadas, salida del verificador Node (92/92). Ver `tests/aceptacion/v03-dos-claves.md` para validación pendiente.

14. ZIP Loosh_Animator_0.0.23_First_Animation.zip, fuentes v0.0.24, auditoría de 153/337 rutas, informe del validador (92 Node + 4 Python aprobadas, rustc ausente). Guía vigente: `docs/NATIVE_VALIDATION.md`.

15. ZIP Loosh_Animator_0.0.24_Native_Consolidation.zip, código v0.0.25, inventario cotejado (154/337), `verificar.py` (94 Node aprobadas) y `test-validation.py` (4 Python aprobadas). Rust pendiente.

16. ZIP Loosh_Animator_0.0.25_Vector_Topology.zip, fuentes v0.0.26, inventario cotejado (154/337), `verificar.py` (96 Node aprobadas) y `test-validation.py` (4 Python aprobadas). Sin compilación Rust.

17. ZIP Loosh_Animator_0.0.26_Bezier_Engine.zip, código v0.0.27, inventario cotejado (155/337), verificador Node (101 aprobadas) y Python (4 aprobadas). Rust, wire y gestos pendientes.

18. ZIP Loosh_Animator_0.0.27_Pen_Tool.zip, código v0.0.28, inventario cotejado (156/337), verificador Node (107 aprobadas), Python (4 aprobadas). Rust, wire y gestos pendientes.


19. ZIP Loosh_Animator_0.0.28_Direct_Selection.zip, fuentes v0.0.29, inventario original cotejado (158/337), verificador Node (113 aprobadas), Python (4 aprobadas). Rust, wire y gestos pendientes.

20. ZIP Loosh_Animator_0.0.29_Parametric_Shapes.zip, fuentes v0.0.30, inventario cotejado (160/337), verificador Node (122 aprobadas) y Python (4 aprobadas); smoke nativo escrito y pendiente.

21. ZIP Loosh_Animator_0.0.30_Pencil_Brush.zip, código v0.0.31, inventario cotejado (162/337), verificador Node (124 aprobadas) y Python (4 aprobadas). Rust no disponible; nuevas pruebas de intersecciones pendientes.

22. ZIP Loosh_Animator_0.0.31_Curve_Intersections.zip, fuentes v0.0.32, inventario cotejado (162/337), 126 Node y 4 Python aprobadas. Rust ausente; 13 pruebas nuevas de regiones no ejecutadas.

23. ZIP Loosh_Animator_0.0.32_Region_Engine.zip, fuentes v0.0.33, inventario cotejado (162/337), 128 Node y 4 Python aprobadas. Rust ausente; 12 pruebas nuevas de booleanas no ejecutadas.

24. ZIP Loosh_Animator_0.0.34_Fill_Tool.zip, fuentes v0.0.34, inventario cotejado (163/337); 134 Node y 4 Python aprobadas; cuatro pruebas Rust de relleno pendientes.

25. ZIP Loosh_Animator_0.0.35_Knife_Tool.zip, fuentes v0.0.35, inventario cotejado (164/337); 140 Node y 4 Python aprobadas; cuatro pruebas Rust de corte pendientes.

26. ZIP Loosh_Animator_0.0.36_Vector_Eraser.zip, fuentes v0.0.36, inventario cotejado (165/337); 146 Node y 4 Python aprobadas; cuatro pruebas Rust de borrado pendientes.

27. ZIP Loosh_Animator_0.0.37_Line_Tool.zip, fuentes v0.0.37, inventario cotejado (166/337); 153 Node y 4 Python aprobadas; Rust y navegador pendientes.

28. ZIP Loosh_Animator_0.0.38_Stroke_Engine.zip, fuentes v0.0.38, inventario cotejado (167/337); 160 Node y 4 Python aprobadas; Rust y navegador pendientes.

29. ZIP Loosh_Animator_0.0.38_Stroke_Engine.zip, fuentes v0.0.39, auditoría 168/337, 167 Node y 4 Python aprobadas; dos pruebas Rust no ejecutadas. Historial Git: `git rev-list --count HEAD` sobre `.git` del ZIP original v0.0.14 devuelve 8; no se dispone de HEAD actual del usuario.

30. ZIP Loosh_Animator_0.0.39_Variable_Width.zip, fuentes v0.0.40, auditoría 169/337, 174 Node y 4 Python aprobadas; cuatro pruebas Rust no ejecutadas.

31. ZIP Loosh_Animator_0.0.41_Eyedropper.zip, fuentes v0.0.41 derivadas de v0.0.40, auditoría 170/337, 183 Node y 4 Python aprobadas; Rust/navegador pendientes.

32. ZIP Loosh_Animator_0.0.41_Eyedropper.zip, fuentes v0.0.42, auditoría 171/337, 190 Node y 4 Python aprobadas. Rust/navegador pendientes.


33. ZIP Loosh_Animator_0.0.43_Brush_Library.zip, fuentes derivadas de v0.0.42, auditoría 172/337; 197 Node y 4 Python aprobadas. Rust/navegador pendientes.

34. ZIP Loosh_Animator_0.0.44_Drawing_Layers.zip, fuentes derivadas de v0.0.43, auditoría 174/337; 203 Node y 4 Python aprobadas; cinco pruebas Rust escritas no ejecutadas.

35. ZIP Loosh_Animator_0.0.45_Vector_Text.zip, fuentes derivadas de v0.0.44, auditoría 176/337; 210 Node y 4 Python aprobadas; cinco pruebas Rust escritas no ejecutadas.

36. ZIP Loosh_Animator_0.0.46_SVG_Interoperability.zip, fuentes derivadas de v0.0.45, auditoría 178/337; 213 Node y 4 Python aprobadas; diez pruebas Rust escritas no ejecutadas.

37. ZIP Loosh_Animator_0.0.47_Vector_Rendering.zip, fuentes derivadas de v0.0.46, auditoría 178/337; 215 Node y 4 Python aprobadas; siete pruebas Rust nuevas escritas no ejecutadas.

38. ZIP Loosh_Animator_0.0.48_V04_Consolidation.zip, fuentes derivadas de v0.0.47, auditoría 181/337 y V04 27/27; 217 Node y 4 Python aprobadas; seis pruebas Rust escritas no ejecutadas. V04 funcional abierto.
39. ZIP Loosh_Animator_0.0.49_Exposure_Engine.zip, fuentes derivadas de v0.0.48, auditoría 182/337 y V05 1/8; 219 Node y 4 Python aprobadas; ocho pruebas Rust escritas no ejecutadas. V04 y V05 funcionalmente abiertos.
40. ZIP Loosh_Animator_0.0.50_Drawing_Engine.zip, fuentes derivadas de v0.0.49, auditoría 183/337 y V05 2/8; 221 Node y 4 Python aprobadas; ocho pruebas Rust escritas no ejecutadas. Aceptación nativa abierta.

41. ZIP Loosh_Animator_0.0.51_DRW_Commands.zip, fuentes derivadas de v0.0.50, auditoría 184/337 y V05 3/8; 223 Node y 4 Python aprobadas; nueve pruebas Rust escritas no ejecutadas. Aceptación nativa e integración global abiertas.

42. ZIP Loosh_Animator_0.0.52_X_Sheet.zip, fuentes derivadas de v0.0.51, auditoría 185/337 y V05 4/8; 231 Node y 4 Python aprobadas. Smoke Chromium bloqueado por política de navegador. Integración nativa y aceptación abiertas.
