# Loosh Animator · v0.0.52 — X-Sheet

### v0.0.52 · X-Sheet (V05, muestra offline)

Nueva ruta `apps/editor/src/panels/P11-x-sheet.tsx`. Sustituye el marcador de la pestaña existente P11 en modo offline por una tabla vertical de 24 filas paginadas, con tres columnas de prueba (Cabeza, Ojos, Boca) y catálogos fijos de nombres. Los intervalos locales tienen IDs numéricos, índices base 0 y rango semiabierto `[start,end)`; la interfaz muestra frames base 1. La celda inicial muestra nombre de dibujo o × para vacío explícito, las continuaciones muestran │ y los huecos muestran ·. Selección por clic, Shift+clic para rango de una columna, y playhead compartido con P10/P12 mediante `Workspace.currentTime/changeTime`. La hoja se mantiene al alternar pestañas en la misma escena; se reinicia al cambiar de escena/documento, cambiar duración o recargar. No cambia el layout por defecto ni el formato de persistencia.

Operaciones locales: asignar dibujo/vacío a rango libre; sustituir o vaciar una exposición existente; ajustar su fin usando la exposición del ancla y el extremo superior del rango (sin ripple ni sobrescritura); dividir en el frame indicado, conservar el ID izquierdo y crear ID derecho; quitar intervalo para dejar un hueco; copiar intersección de intervalos con selección (incluye blancos y huecos), pegar con IDs nuevos en un rango libre de la misma columna. Copias son internas a P11 y no modifican el portapapeles del sistema. Las ediciones producen snapshots inmutables con 32 pasos de undo/redo y truncamiento de rama; rechazo/no-op no modifica historial ni consume IDs. Presupuesto provisional de 4096 intervalos por columna y 16384 IDs de sesión. Tres columnas fijas, sin arrastre de rangos, multi-columna, ripple, catálogo real, miniaturas ni vinculación al lienzo. La hoja local no llama a DrawingSession Rust, Dispatcher, wire, guardado ni historial global; P11 nativo muestra una advertencia de indisponibilidad. El mecanismo es una maqueta funcional de edición temporal, no un segundo modelo documental autorizado. No añade handlers registrados (34), dependencias ni cambios al esquema 6. P13, onion skin, integración documental y prueba de pelota siguen pendientes.

Evidencia: `npm run test:xsheet` 8/8; `python scripts/verificar.py` sin flags 231/231 Node (incluye las ocho de P11); `python scripts/test-validation.py` 4/4 Python. Se prueban semántica de intervalos, límites, rechazos atómicos, identidad, split/resize, blank/gap, copia/pegado, historial y selección/seek con componente simulado; la conexión Workspace se comprueba por transpilación y aserciones estructurales. Se intentó smoke en Chromium headless con servidor local: navegación bloqueada por `ERR_BLOCKED_BY_ADMINISTRATOR`; no se certifica interacción real. Sin compilación Rust/Cargo (no disponibles) ni typecheck integral. Inventario 185/337 (54.90 %), V05 4/8 (50 %), V04 27/27 con aceptación abierta. Siguiente prevista v0.0.53: Drawing Substitutions P13, sin ampliar alcance.

### v0.0.51 · DRW Commands (V05 experimental)

Nueva ruta `engine/crates/flush-commands/src/drw.rs` y pruebas en `engine/crates/flush-commands/tests/drw.rs`. `DrawingSession` posee un Element y todos los tracks que el propietario le adjunta, con catálogos de recursos preaprovisionados e inmutables. `DrawingEdit` delega DRW-001 crear, 002 duplicar por remap, 003 eliminar, 004 renombrar, 005 asignar exposición, 006 extender/acortar, 007 dividir, 008 limpiar a Blank explícito, 009 sustituir. La sesión reutiliza Access y Context del dispatcher; las operaciones sobre dibujos requieren Object y sobre exposiciones Timeline. Revisión esperada y permisos verificados; cada edición se prepara sobre una copia y se valida antes de publicar. No hay cambios de estado ni consumo de IDs ante error. No-op no incrementa revisión. Se rechazan tracks de otro Element, grids distintos, IDs activos duplicados entre tracks y referencias inexistentes. Eliminar revisa todos los tracks adjuntos; los externos siguen siendo responsabilidad del propietario.

Historial experimental de snapshots con 32 pasos reversibles, revision monotónica y truncamiento de redo al ramificar. Los IDs de dibujos y exposiciones introducidos durante la sesión no se reutilizan tras undo o ramificación; no es un asignador global. Límites provisionales: 64 tracks, 16384 intervalos totales, 16384 referencias de arte y 16384 IDs por registro de sesión. El catálogo de geometrías debe contener copias independientes preparadas por el propietario; no se realiza clonación ni asignación global de recursos. Los tracks y recursos no se crean desde la sesión. DRW-010/011, eliminación de intervalos a gap mediante comando, permisos de capas de escena y persistencia siguen pendientes. No se conecta todavía a ProjectSnapshot, Dispatcher, wire ni historial global; los 9 comandos experimentales no se suman a los 34 handlers registrados. Sin cambios al esquema 6 ni a la interfaz.

Evidencia: `python scripts/verificar.py` sin flags: 223/223 Node (dos nuevas comprobaciones estáticas); `python scripts/test-validation.py`: 4/4 Python. Nueve pruebas Rust escritas en tests/drw.rs, incluidas en --core y `cargo test -p flush-commands --test drw`; no ejecutadas por ausencia de rustc/Cargo. Casos: creación/renombrado/eliminación reversible, referencias compartidas, split/resize/sustitución/blank, rechazo atómico, permisos/revisión/no-op, ramificación e IDs, duplicación por remap, duplicados al adjuntar y retención de historial. Navegador, typecheck integral y aceptación nativa pendientes. Inventario 184/337 (54.60 %), V05 3/8 (37.5 %), V04 27/27 con aceptación abierta. Siguiente v0.0.52: X-Sheet, con conexión real al documento aún pendiente.

### v0.0.50 · Drawing Engine (V05)

Nueva ruta `engine/crates/flush-document/src/drawings.rs`: modelo en memoria `Element` (colección nombrada con ElementId) y `Drawing` (DrawingId, nombre, ArtLayers). La colección es propietaria del índice de dibujos activos y entrega `DrawingScope` prestado directamente a `ExposureTrack` de v0.0.49. `resolve_frame` devuelve un dibujo prestado, vacío explícito o gap; rechaza un track de otro Element y una referencia inexistente. Varias entidades/tracks pueden consultar el mismo Drawing sin copiar geometría; renombrar no cambia IDs ni exposiciones. Crear inicializa las cuatro superficies; la sustitución de superficies valida referencias a geometrías y assets raster aportados por el propietario y excluye geometrías compartidas entre dibujos del mismo Element. Los assets raster se tratan como referencias de recursos existentes, no buffers editables.

Duplicar requiere ID nuevo y un mapa exacto uno-a-uno de GeometryId fuente a destino; conserva orden, visibilidad, bloqueos, superficie activa y referencia de fill, sin alterar la fuente. El llamador prepara copias geométricas independientes y sus IDs internos (vértices/segmentos); este módulo no clona los datos de geometría ni asigna IDs globales. Eliminar rechaza referencias en los ExposureTrack del mismo Element suministrados por el propietario, sin generar vacíos o eliminar recursos externos implícitamente; la lista completa de tracks y los catálogos auténticos son responsabilidad del futuro documento. Se impide reutilizar DrawingId retirados en la vida de un Element. Límite provisional 4096 identidades por Element, incluidas retiradas, nombres no vacíos de hasta 1024 bytes; los nombres no son claves únicas. La validación y sustitución de superficies son APIs de propietario, no comandos de edición ni garantía de permisos globales. Sin cambios de esquema 6, dependencias, interfaz o handlers (34). El modelo aún no está incorporado a ProjectSnapshot ni a la evaluación/render de escena; DRW-001–008, undo/redo, duplicación real de recursos, persistencia, P11/P13 y onion skin pendientes. V04 conserva aceptación abierta.

Evidencia: `python scripts/verificar.py` sin flags: 221/221 Node (dos comprobaciones estructurales nuevas, no ejecución Rust); `python scripts/test-validation.py`: 4/4 Python. Ocho pruebas Rust unitarias escritas en drawings.rs, incluidas en `--core` y `cargo test -p flush-document`, sin ejecutar por ausencia de rustc/Cargo. Casos: identidad y retiro, dos tracks comparten el mismo dibujo, blank/gap, pertenencia, referencias de arte, remap y copia de metadatos, rechazo atómico, eliminación protegida y presupuesto. Sin validación nativa, navegador ni typecheck integral. Inventario 183/337 (54.30 %), V05 2/8 (25 %), V04 27/27. Siguiente v0.0.51: DRW Commands, comenzando la conexión documental transaccional; no declarar V05 aceptado.

### v0.0.49 · Exposure Engine (V05 inicial)

Nueva ruta `engine/crates/flush-animation/src/exposure.rs`, exportada por el crate. Modelo aislado de `ExposureTrack` con TrackId, EntityId, ElementId y cuadrícula fija de composición. Intervalos ordenados `[start,end)` en índices de frame base 0, ExposureId estable y contenido DrawingId o Blank explícito. Gap representa ausencia de intervalo; ambos tipos de vacío se distinguen, y su proyección transparente aún no está conectada. `ExposureGrid` normaliza FPS racionales y permite convertir límites a `Time` reducido y consultar subframes por floor exacto; seek sin recorrer frames previos mediante búsqueda binaria. El modelo usa índices en memoria, no introduce todavía representación persistente ni migración. Retiming pendiente de decidir explícitamente por segundos o frames.

`insert` rechaza solapamientos y duplicados activos; `set_content` sustituye o limpia explícitamente conservando ID/rango; `resize_end` extiende o acorta sin ripple; `split` conserva ID izquierdo y requiere ID derecho nuevo reservado por el propietario; `remove` deja un gap. No hay sobrescritura ni fusión implícita. Las validaciones preceden a la mutación; no son transacciones del documento ni undo/redo. El propietario suministra `DrawingScope` (ElementId y conjunto de DrawingId); se comprueba pertenencia al insertar/sustituir y se puede revalidar ante cambios de colección. La autenticidad del catálogo, unicidad global, no reutilización de IDs retirados y cambios atómicos entre entidades quedan a cargo del futuro documento. Límites provisionales: 4096 intervalos por track, 10^9 frames, cota conservadora frames × denominador de FPS <= MAX_TIME_PART. Sin nuevos handlers (34), dependencias, esquema, persistencia, cambios de interfaz ni alteraciones en tracks continuos. DRW-005/006/007/008 aún no registrados. V04 conserva aceptación abierta.

Evidencia: `python scripts/verificar.py` sin flags, 219/219 Node (dos comprobaciones estructurales nuevas, no ejecución Rust); `python scripts/test-validation.py`, 4/4 Python. Ocho pruebas Rust unitarias escritas y accesibles mediante `--core` y `cargo test -p flush-animation`, no ejecutadas por ausencia de rustc/Cargo. Incluyen holds, blank/gap, límites, seek racional, rechazo atómico, pertenencia, split, resize, eliminación, presupuesto y tracks independientes. No se certifica compilación nativa ni navegador/typecheck. Inventario 182/337 (54.01 %), V05 1/8 (12.5 %), V04 27/27. Siguiente v0.0.50: Drawing Engine, identidad de Element y Drawing compartido. X-Sheet, sustituciones, onion skin, persistencia y prueba de pelota siguen pendientes.

### v0.0.48 · V04 Consolidation

Se incorporan las tres rutas restantes de V04: `flush-assets/src/palette.rs`, `flush-engine/tests/hebilla.rs` y `tests/aceptacion/v04-hebilla.md`. El modelo aislado de paleta usa `SwatchId` opaco, nombres, RGBA validado, fuentes directas o vinculadas y resolución bajo demanda. Editar una muestra afecta a todas las referencias resueltas en esa paleta; desvincular copia explícitamente el color. El borrado rechaza referencias proporcionadas por el propietario, no descubre vínculos documentales. Se prohíbe reutilizar IDs retirados durante la vida de la paleta; límite provisional de 4096 IDs totales, incluidos retirados. No hay persistencia, catálogo multipaleta, APP-007/008/009/015 ni integración P07/documento; no se altera `Paint` o esquema 6.

La prueba vertical de la hebilla usa dos rectángulos cerrados de 48×48 y 16×16 en un proyecto temporal 64×64. Diferencia booleana aislada, área 2048, dos anillos y un hueco; materialización con IDs reservados y creación de entidad de fixture mediante API documental (no VEC-012). APP-001 recolorea con undo/redo y conserva topología; consulta de geometría verifica el resultado. El test wire guarda y reabre la escena, compara huella e identidad, comprueba píxeles interior/hueco/exterior en RGBA, exporta PNG por EXP-002 y comprueba firma, dimensiones, COMPLETE y archivo original intacto. No decodifica los píxeles del PNG. La prueba sin wire se incluye en `--core`; la prueba completa en el validador aislado de Cargo. Ver `tests/aceptacion/v04-hebilla.md` para pasos, resultados esperados y aceptación manual pendiente.

Evidencia: 217/217 Node (dos comprobaciones estructurales nuevas, no ejecución de Rust); 4/4 Python. Seis pruebas Rust escritas (cuatro de paleta, dos de hebilla), no ejecutadas por ausencia de rustc/Cargo. No se certifican compilación, render real, navegador, typecheck integral ni paridad comercial. Sin nuevos handlers (34), cambios de esquema, dependencias externas o layout. Cobertura 181/337 (53.71 %), V04 27/27 (100 % de rutas). **V04 funcional permanece abierto**: VEC-012, robustez geométrica, Merge Drawing, paletas documentales, fuentes/texto, art layers, SVG integrado, validación de raster y aceptación nativa/visual. Las propuestas adicionales de Illustrator no se incorporan al roadmap. Siguiente entrega prevista v0.0.49: V05, modelo de exposiciones y dibujos; avanzar de forma incremental no equivale a certificar V04.

### v0.0.47

El exportador EXP-002 de secuencias PNG consume ahora `GeometryRow.topology` y `width_profile` directamente, sin reinterpretar el SVG del viewport. `DrawRow` y `raster_scene` conservan el orden de rectángulos y trazados, la evaluación temporal de la proyección, las transformaciones afines, el fondo transparente y la composición normal source-over. El rasterizador de referencia `flush-export/src/vector.rs` aplana cúbicas adaptativamente (tolerancia objetivo 0.125 píxeles en espacio de salida mediante cota de escala); usa cuatro muestras por píxel de trazado, reglas NonZero/EvenOdd, extremos planos/redondos/cuadrados y uniones aproximadas de polilínea redondas/bisel/inglete con límite 4. Los perfiles T23 se rasterizan mediante la silueta derivada `width_outline`. Relleno lineal/radial de dos colores RGBA en caja local, Pad/Repeat/Reflect; se aplica también a rectángulos. Los rectángulos conservan la cobertura anterior de centro de píxel, sin AA. Los trazados se promedian en premultiplicado antes de componer por objeto; no es multisampling global ni coincidencia garantizada con el SVG del navegador. Los valores de color siguen el muestreo sRGB de T20, no gestión de color avanzada.

Límites provisionales: 2048 filas, 16,777,216 píxeles, 16384 aristas aplanadas por trazado, presupuesto de trabajo compartido 134,217,728 unidades ponderadas por aristas/muestras. Se rechazan relleno de contornos abiertos, gradientes de trazo, blend no normal, matrices singulares y errores de precisión/presupuesto; bisel en rectángulos sigue no soportado. La salida es CPU de referencia de coste proporcional a píxeles de la caja por aristas, no backend de producción; puede rechazar escenas grandes. `write_scene_sequence` usa la ruta anterior de limpieza de archivos creados y marcador COMPLETE, sin sobrescribir directorios. Sin cambio de esquema 6, layout, dependencias externas ni handlers (34). Las dos rutas nuevas (módulo y suite de raster) son auxiliares, no están en las 337 rutas originales. Inventario 178/337 (52.82 %), V04 24/27 (88.89 %).

Evidencia: `python scripts/verificar.py` sin flags: 215/215 Node (dos comprobaciones estructurales nuevas, no ejecución del rasterizador); `python scripts/test-validation.py`: 4/4 Python. Siete pruebas Rust nuevas en `tests/vector_raster.rs` y una prueba de gradiente de rectángulos actualizada; no ejecutadas (rustc/Cargo ausentes). Sin validación de compilación nativa, PNG real, navegador, typecheck integral o rendimiento. Usar documentos de prueba. Siguiente v0.0.48 V04 Consolidation; pendientes `palette.rs`, `v04-hebilla.md`, `hebilla.rs` y aceptación funcional.

Exportar desde un archivo de prueba: `cargo run -p flush-engine --features wire --example export_png -- prueba.flush salida-v047 0 0` (directorio nuevo; rango inclusivo base 0).

### v0.0.46

Intercambio SVG estático experimental separado del documento: lector de paths M/L/H/V/C/Q/Z absolutos y relativos, rect/line/polygon/polyline normalizados, colores sólidos, opacidad, fill-rule, cap/join y matriz afín. Escritor M/C/Z con reporte de cuantización RGB por objeto; rechaza incompatibilidades y no hornea efectos. Modelo `VectorArtwork`, IDs nuevos a cargo del llamador, límites de recursos y rechazo explícito de XML activo/externo. Ver [subconjunto SVG](docs/SVG_SUBSET.md) y ejemplo `cargo run -p flush-export --example svg_roundtrip -- fixtures/svg/v04-subset.svg prueba-v046.svg`. Sin integración EXP-004 ni importación al editor, sin nuevos paquetes externos ni cambio de esquema (6). 213 Node (3 estructurales nuevas), 4 Python; diez pruebas Rust escritas sin ejecutar. 178/337 rutas, V04 24/27.

### v0.0.45

T17 Texto: borrador de una línea en P02, fuente de previsualización local (Segoe UI/Arial/Serif), tamaño 1–200, alineación y color de relleno P07; clic para colocar o reemplazar en el lienzo y Esc para cancelar. La entrada admite Unicode, protege la captura durante composición IME y no crea entidades. Vista previa SVG de navegador, no texto persistente ni contornos de fuente real. Nuevo módulo Rust `flush_geometry::text` para componer una línea a partir de glifos cúbicos posicionados por un adaptador externo; escala por unidades/em, alineación por avance, preservación de huecos orientados y materialización explícita a VectorPath con IDs suministrados por el llamador. El adaptador OpenType, shaping, fallback determinista, APP-011/012/013/016, persistencia e integración editor-motor siguen pendientes. Sin cambio de esquema (6), fuentes empaquetadas ni dependencias externas. `npm run test:text`: siete pruebas Node; cinco pruebas Rust escritas no ejecutadas. 176/337 rutas (52.23 %), V04 22/27. Rust, navegador y typecheck integral pendientes.

### v0.0.44

P04 experimental desde Window → Superficies de dibujo. Modelo Rust independiente con cuatro superficies, pertenencia única de referencias, visibilidad, bloqueo, orden y referencia de relleno. El panel permite experimentar con sus ajustes en sesión, sin aplicar cambios al lienzo ni ejecutar HIE-012. No hay persistencia, enrutamiento de dibujo, resolución de referencias o proyección de superficies todavía. Sin cambio de esquema. `npm run test:art-layers`: seis pruebas Node; cinco pruebas Rust escritas sin ejecutar. 174/337 rutas (51.63 %), V04 20/27. Rust y navegador pendientes.

### v0.0.43

P08 Pinceles: abrir desde Window → Pinceles · P08 o Draw → Pinceles. Cinco presets vectoriales iniciales de T10/T11 con tamaño, presión (solo T11), suavizado y simplificación; miniaturas calculadas por los constructores reales (tamaño visual limitado a 26). Elegir un preset configura P02 y selecciona la herramienta correspondiente, sin tocar el documento; el color sigue viniendo de P07. Hasta 24 presets propios por sesión, capturados desde P02 o importados por JSON v1; exportación mediante texto JSON copiable y eliminación de presets propios. Importar no aplica el preset. Sin APP-014 documental, sin cambios de esquema (6); raster, dureza, espaciado, textura y jitter pendientes. `npm run test:brushes`: siete pruebas. 172/337 rutas (51.04 %); validación Rust y navegador pendiente.

### v0.0.42

P07 Colores y paletas: abrir desde Window → Colores y paletas · P07 o Draw → Paletas. Panel opcional dentro del inspector, sin modificar las distribuciones predeterminadas. Relleno y trazo separados, RGB/HSV, hex de 6/8 dígitos, alfa, hasta 24 muestras nombradas por sesión (añadir, seleccionar, renombrar, eliminar). P07 configura T09/T14/T15/T16 y la tinta de T10/T11; al elegir un color activa la opción Paleta en T19 (relleno) o T13/T22 (trazo). P02 conserva sus colores manuales y muestras T20. T21 admite los colores activos como extremos; mantiene dos stops. T20 sincroniza el canal de origen con P07, y conserva su transferencia previa a P02. No se modifican figuras existentes hasta ejecutar una operación de dibujo/apariencia; muestras de sesión no son recursos vinculados ni persistentes. Sin cambios de esquema (6). `npm run test:swatches`: siete pruebas. 171/337 rutas (50.74 %); validación Rust/navegador pendiente.

### v0.0.41

T20 Cuentagotas: clic en un objeto visible del contexto actual en modo Rust (lectura o escritura). Color toma RGBA de relleno o trazo; Apariencia también recoge estilo de trazo sólido uniforme o gradiente de relleno. P02 muestra RGBA hexadecimal y activa la muestra en T13/T19/T22 y T21 si corresponde. Puedes editar el grosor de T22 o elegir una paleta manual; Restablecer T20 limpia la muestra. El muestreo no altera documento, selección o historial; los comandos de aplicación conservan permisos. No es muestreo de píxel compuesto, ni copia integral de apariencia. Sin cambios de esquema (6). `npm run test:eyedropper`: nueve pruebas. 170/337 rutas (50.45 %), Rust y navegador pendientes.

### v0.0.40

T21 + APP-004 experimental: selecciona una figura cerrada visible con T01, activa T21, ajusta colores inicial/final, modo lineal/radial, ángulo o radio y extensión en P02; clic dentro de la composición para aplicar a esa selección. Dos colores RGBA, coordenadas normalizadas de la caja; SVG deriva el gradiente sin cambiar geometría. Formato 6 (lector de 1–5 compatibles). Gradientes de trazo, stops intermedios, gizmos y PNG pendientes. `npm run test:gradient`: siete pruebas Node. Rust y navegador pendientes; no usar archivos importantes antes de consolidar. 169/337 rutas presentes (50.15 % estructural).

### v0.0.39

T23 + APP-003 experimental: crea una línea con T13 (extremo plano), selecciónala con T01, activa T23, elige ancho local en P02 y haz clic cerca de su eje. Cada clic crea o actualiza una muestra (distancia local normalizada, ancho absoluto simétrico). Interpolación lineal; 2–64 muestras, 0.1–500 unidades, extremos obligatorios. Restablecer elimina el perfil. El documento conserva la línea y los IDs; el visor usa una silueta derivada y su caja. APP-003 reversible, formato 5 con lectura de esquemas 1–4 compatibles. No se admiten curvas, perfiles asimétricos, uniones, extremos redondos/cuadrados, edición directa, corte o borrado mientras haya perfil. El ancho uniforme de APP-002 no escala los perfiles; para volver al trazo uniforme, restablecer primero. Exportación PNG de paths pendiente. `npm run test:width`: siete pruebas Node. Rust y navegador pendientes; no utilizar archivos importantes antes de consolidación.

### v0.0.38

T22: elige color, grosor, extremo y unión en P02 y haz clic sobre una geometría visible editable del contexto actual en modo Rust de escritura. APP-002 cambia únicamente el trazo. `npm run test:stroke`: siete pruebas Node. Smoke nativo ampliado sin ejecutar; no se modifica el formato de archivo, ni se implementa todavía rasterización avanzada o ancho variable. A01–V04 abiertos.

### v0.0.37

T13 Line Tool: arrastra en el lienzo de escritura Rust para crear un trazado abierto de dos anclas mediante VEC-001. P02: grosor 0.1–100 y base angular. Shift ajusta dirección a múltiplos de 45° relativos a esa base; sin Shift se ajustan los extremos a guías/cuadrícula visibles cuando el ajuste esté activo y dentro de tolerancia. Con Shift prevalece el ángulo en el extremo final. El color oscuro es provisional; no hay snap a otras geometrías. Un gesto, una operación; Escape cancela. `npm run test:line`: siete pruebas Node. Rust y navegador pendientes, sin cambios de formato o dependencias. A01–V04 abiertos.

### v0.0.36

T12 + VEC-015 experimental: selecciona un path raíz abierto sin relleno de la capa activa; en Goma elige Vector, dureza 100% y tamaño (diámetro en unidades de escena, 1–500). Mantén el puntero para ver el círculo y suelta para confirmar una sola estampación, no un barrido. El motor clasifica subcurvas por la envolvente convexa de los controles y cajas de control en escena, retiene celdas ambiguas de diámetro <= 0.01 y conserva cúbicas locales por De Casteljau. Conserva los IDs de extremos sobrevivientes y del primer fragmento retenido por segmento. El borrado completo de una entidad elegible es reversible y restaura orden. No-op si no hay tramos inequívocamente interiores. Límite 128 segmentos fuente, 256 piezas, 32768 visitas, profundidad 32; rechazo atómico si se exceden. Recorta la línea central, no el grosor visible ni siluetas cerradas. Grupos, primitivos, composiciones animadas, raster, dureza variable y barrido continuo pendientes. Sin cambio de esquema. `npm run test:eraser`: seis pruebas Node; cuatro pruebas Rust escritas sin ejecutar. A01–V04 abiertos.

### v0.0.35

T18 + VEC-009 experimental: selecciona un trazado abierto sin relleno y arrastra un corte recto. Un único contacto transversal interior permite dividir la cúbica local en dos contornos con extremos independientes dentro de la misma entidad. Conserva estilo, IDs existentes y primer segmento; reserva tres nuevos IDs. No-op si no hay contacto; rechaza ambiguos, tangencias, extremos, múltiples contactos, grupos, primitivos y composiciones animadas. P02 solo ofrece Recto; libre, snap y corte de figuras cerradas pendientes. Formato 4 sin cambios. `npm run test:knife` verifica integración simulada y permisos; cuatro pruebas Rust escritas pero no ejecutadas. `python scripts/validate-native.py` para la consolidación. A01–V04 siguen abiertos.

### v0.0.34

T19 + VEC-016 experimental: clic en una cara acotada del arreglo poligonal derivado de paths raíz visibles con trazo y sin relleno, de la capa Drawing activa; transformaciones a escena, anillo exterior y huecos, nueva entidad Region Fill detrás de los trazos, IDs nuevos y un patch InsertRoot. No modifica las fuentes ni las vuelve dependencias vivas. Exterior/borde son no-op; rechaza capas no editables, composiciones animadas, solapes/ambigüedades y cierre de huecos distinto de cero. P02 ofrece cinco colores provisionales; raster y cierre automático no implementados. Rectángulos legacy, pinceladas rellenas, grupos y otras capas no son fronteras. Repetir clic crea otra entidad, no recolorea la anterior. Formato 4 sin cambios. `npm run test:fill` verifica comandos, gestos simulados y permisos HTTP; `python scripts/verificar.py --core` incluye cuatro nuevas pruebas Rust de integración aún no ejecutadas. A01–V04 siguen abiertos.

### v0.0.33

`flush-geometry/src/regions.rs`: booleanas experimentales sobre arreglo poligonal derivado. `boolean_paths(a,b,op,options)` exige dos paths cerrados en coordenadas comunes; respeta winding por operando, cancela fronteras interiores, recorre anillos orientados y conserva procedencia por arista. Unión, intersección, diferencia ordenada A−B y XOR. `BooleanResult` devuelve área, anillos y resultado vacío válido; `to_polygon_path(first_id)` es conversión explícita a líneas elevadas a cúbicas, no recuperación de curvas originales. El llamador debe reservar `required_ids()` IDs globales frescos; no se mutan los operandos. Sin integración VEC-012, UI, historial, estilos, transformaciones o guardado. Rechaza solapamientos colineales y casos ambiguos detectados; hereda tolerancias y presupuestos de v0.0.32. 128 Node (dos nuevas comprobaciones estáticas) y 4 Python aprobadas; 12 pruebas Rust nuevas escritas, no ejecutadas. Validar `python scripts/verificar.py --core` antes de extender el motor. V04 sigue abierto; propuesta siguiente: T19 Fill Tool.

### v0.0.32

`flush-geometry/src/regions.rs`: mapa planar experimental derivado de cuerdas adaptativas de curvas cúbicas, en coordenadas comunes. Segmenta cruces poligonales, suelda nodos dentro de tolerancia explícita, conserva GeometryId/SegmentId e intervalo paramétrico aproximado por arista. Recorridos de semiaristas, exclusión de puentes de los límites de caras, caras acotadas y huecos por contención, área, muestra interior, winding EvenOdd/NonZero por path y localización puntual. Las líneas abiertas pueden delimitar caras pero no aportan winding. No consume candidatos cúbicos v0.0.31 ni modifica paths authored. Tolerancias locales provisionales 0.05 (aplanado) y 1e-7 (soldadura); 1024 cuerdas de entrada y 4096 aristas derivadas como máximos; se rechazan solapes colineales, degeneraciones, presupuestos y casos ambiguos detectados. Topología aproximada sin certificación ni cierre configurable de huecos. No se implementan aún booleanas, relleno interactivo T19, cambios UI, documento ni schema. 126 Node (dos nuevas comprobaciones estáticas) y 4 Python aprobadas; 13 pruebas Rust nuevas en `tests/regions.rs`, no ejecutadas. Validar con `python scripts/verificar.py --core`; A01–V04 abiertos.

### v0.0.31

`flush-geometry/src/regions.rs`: API experimental de contactos entre pares de cúbicas o segmentos authored expresados en un sistema común. Subdivisión de Casteljau y rechazo por cajas del casco de control, intervalos de parámetros, refinamiento Newton amortiguado y descenso por coordenadas, residual explícito. Contactos transversales, tangencias/estacionarios, extremos y casos no resueltos son candidatos, no raíces certificadas; igualdad exacta de controles (directa/invertida) es un caso separado. Presupuesto 262144 visitas, 2048 hojas, 64 niveles; errores explícitos sin lista parcial. Tolerancias provisionales: 1e-5 paramétrica, 1e-6 espacial (residual), margen f64 dependiente de escala. `split_transverse_pair` verifica residual y ángulo, divide dos paths distintos de forma atómica, sin soldar vértices ni alterar la silueta deliberadamente. No resuelve solapes parciales, curvas constantes, autointersección dentro de una cúbica, arreglo planar, regiones ni booleanas. Sin integración UI/documento; mismo schema 4. 124 Node + 4 Python aprobadas; 14 pruebas Rust escritas en `tests/regions.rs`, no ejecutadas. `python scripts/verificar.py --core` incluye la nueva prueba de integración sin resolver dependencias externas. Documento maestro actualizado; A01–V04 abiertos.

### v0.0.30

T10 (N): arrastrar para dibujar un path abierto con ancho, suavizado y simplificación configurables en P02. T11 (B): pincel vectorial con contorno cerrado, presión de lápiz digital cuando está disponible y ancho fijo con ratón; clic genera punto. Usa VEC-001, un gesto = una transacción, Escape cancela; schema 4 sin cambios. El modo Raster se rechaza explícitamente; contornos con giros cerrados pueden auto-intersectarse, sin unión de dabs ni perfil de presión editable. Color fijo provisional y P08 pendiente. 122 Node + 4 Python aprobadas; manejadores probados con viewport simulado, no en navegador real. Smoke nativo ampliado (etapa 08), no ejecutado; sin nuevas pruebas Rust. Ejecutar `python scripts/validate-native.py` antes de usar documentos importantes. Para probar en modo escritura: compilar host, ejecutar `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write`, abrir `http://127.0.0.1:5173/?engine=write`. Documento maestro actualizado.

### v0.0.29

T15/T16: elipse, círculo, arco abierto, polígono y estrella; arrastre y Shift, P02 configura ángulos, lados, radio interior y esquinas. VEC-003 conserva parámetros y cache cúbica en schema 4 (lee 1–3); P01 muestra parámetros de solo lectura. T02 + Enter sobre una primitiva nueva ejecuta VEC-017 para convertir a trazado libre y conservar IDs, undo restaura parámetros. No convierte todavía rectángulos antiguos. Edición paramétrica posterior, exportación PNG de paths y gestos nativos sin validar. 113 Node + 4 Python aprobadas; seis pruebas Rust y smoke ampliado escritos, no ejecutados. Ejecutar `python scripts/validate-native.py` antes de usar documentos importantes. Documento maestro actualizado.

### v0.0.28

T02 en modo Rust: selecciona un path, arrastra un vértice o una tangente; Shift refleja el control opuesto, Alt+arrastre de ancla saca el control saliente; clic en marcador de segmento subdivide a t=0.5. Escape cancela arrastre. VEC-004/006/007, topología proyectada, parches reversibles y schema 3 conservado. No se implementan selección de regiones, modos P02, eliminación de vértices ni exportación PNG de paths. 107 Node + 4 Python aprobadas; tres pruebas Rust nuevas y smoke nativo ampliado sin ejecutar. Ejecutar `python scripts/validate-native.py` antes de usar documentos importantes. Documento maestro actualizado.

### v0.0.27

T09: clic para ancla, arrastre para tangentes, clic en primer vértice para cerrar, Enter para confirmar abierto, Backspace para retirar última ancla, Escape cancela. Usa P02 Suave/Esquina, relleno y trazo. En modo escritura Rust, VEC-001 crea un contorno raíz con IDs persistentes y undo/redo. Proyección SVG y selección T01; schema 3 conserva paths (lectura legacy 1/2). Exportación PNG de paths no soportada; se rechaza explícitamente. No se ha validado Rust ni la UI real. 101 Node + 4 Python aprobadas. Para probar: `python scripts/validate-native.py`; si pasa, usar host del informe o compilar `cargo build -p flush-engine --features wire --example bridge_host`, `node scripts/test-pen-native.mjs target/debug/examples/bridge_host.exe` y `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write`. Abrir `http://127.0.0.1:5173/?engine=write`. Usar archivos de prueba.

### v0.0.26

Amplía `flush-geometry/src/paths.rs`: CubicBezier, derivadas primera/segunda, tangente opcional, extremos analíticos por eje, bounds locales de segmentos y paths, y aplanado adaptativo con parámetros originales. Tolerancia local positiva, margen de precisión f64 y límites de 65 536 aristas/32 subdivisiones de profundidad; devuelve error explícito si no alcanza la tolerancia, sin resultado parcial. La cota es matemática en aritmética real, no certificada en intervalos. 96/96 Node y 4/4 Python; doce nuevas pruebas Rust escritas, no ejecutadas. Sin integración de trazados con documento, renderer o UI todavía. No se añaden dependencias ni rutas arquitectónicas. Validar con `python scripts/verificar.py --core` y después `python scripts/validate-native.py`.

### v0.0.25

`flush-geometry/src/paths.rs`: trazados cúbicos authored con IDs tipados, contornos abiertos/cerrados, reglas de winding almacenadas, evaluación, movimiento de anclas y controles, inversión y subdivisión de Casteljau con remapeo de IDs/parámetros. API pura, no integrada aún con el documento ni la UI. Las regiones, booleanas, persistencia de paths y herramientas siguen pendientes. Diez pruebas Rust preparadas; validar con `python scripts/verificar.py --core` o con `python scripts/validate-native.py`. Consolidación A01–V03 pendiente; no se cambian el backend ni el formato de archivo.

### v0.0.24

Validador escalonado `python scripts/validate-native.py` con informe JSON, logs separados y workspace Cargo aislado del laboratorio. Añade prueba vertical V01 de creación, movimiento, undo/redo, guardado y reapertura. No cambia el diseño ni añade nuevos motores. Ver [guía de consolidación](docs/NATIVE_VALIDATION.md). No se certifican los gates sin evidencia nativa y visual.

### v0.0.23

P10/P12 conectados a tracks confirmados en modo Rust; edición numérica de claves, curvas lineal/step, seek y reproducción consultiva con salto de frames si el host tarda. Volver a editar sale de la vista temporal. `flush-export` genera PNG RGBA8 desde la primera composición de un archivo guardado, con límites y carpeta nueva. Ver `tests/aceptacion/v03-dos-claves.md`. No es el backend GPU definitivo; compilación Rust y pruebas de UI nativa pendientes. El fixture se genera después de validar el smoke, no se distribuye un binario no comprobado.


**Estado actual:** [Documento maestro de avance](docs/DEVELOPMENT_PROGRESS.md). Interfaz offline de muestra y modo optativo de lienzo Rust de prueba con T14, T01, selección, movimiento y undo/redo; nuevo núcleo pendiente de validación nativa. A01 permanece abierto.

- `npm run dev`: interfaz sin instalación npm.
- `python scripts/verificar.py --core`: regresiones Node y compilación directa del núcleo Rust (incluidos comandos), sin dependencias externas.
- `python scripts/verificar.py --native`: también Cargo, JSON y comparación PNG Rust; requiere dependencias.

### v0.0.22

`flush-animation`: tiempo racional no negativo, tracks de posición local y opacidad de rectángulos, claves con IDs persistentes, interpolación lineal/step y evaluación sin mutación. TIM-013 y ANI-001/002/003/004/007 con parches por track; edición inicial de una clave y movimiento absoluto con rechazo de colisiones. `tracks` (máximo dos por página) y `geometry_at` permiten consultas del host sin alterar revisión; `geometry` sigue siendo la vista de edición estática. La UI P10/P12 aún es mockup. No hay play/seek interactivo ni exportación PNG temporal. Nuevo esquema de persistencia 2; lectura de esquema 1 sin tracks, nuevas escrituras requieren lector 2. Usar copias de prueba; no abrir guardados nuevos con versiones anteriores. La reagrupación se rechaza mientras existan tracks en esa composición (retiming espacial pendiente). 87/87 Node, diez pruebas Rust sin dependencias y una prueba de migración JSON escritas, no ejecutadas aquí. Smoke nativo escrito y pendiente.

```cmd
python scripts/verificar.py --core && cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-animation-native.mjs target/debug/examples/bridge_host.exe
```

### v0.0.21

TRF-002 a TRF-005: rotar, escalar, sesgar y cambiar pivote mediante parches completos de Transform, con matrices de escena/padre/local, preservación de pivote y rechazo de singularidad/bloqueo. T03–T07: manipuladores de escena para rectángulos seleccionados, preview SVG, Shift uniforme/15°, Escape cancela. Seleccionar con V, después elegir la herramienta correspondiente; T07 solo una hoja. P02 avanzado, alineación real y snapping de objetos pendientes. 82/82 Node, cuatro nuevas pruebas Rust escritas y smoke ampliado, sin ejecución nativa. Recompilar host antes de usar modo escritura. No cambia layout ni dependencias.

### v0.0.20

`flush-document/hierarchy.rs` y `flush-commands/hie.rs`: HIE-002 agrupa hermanos contiguos, HIE-003 desagrupa un grupo neutro, TRF-011 cambia el padre de una entidad en la misma capa preservando su matriz global. Se usa descomposición afín canónica con comprobación relativa de error; se rechazan matrices singulares o mal condicionadas. Parches retienen registros cambiados, no snapshots completos permanentes (máximo estimado 1 MiB y 256 registros, un parche de jerarquía por transacción). El contador de IDs nunca retrocede. Proyección geométrica recorre grupos y capas, compone matrices e incorpora bloqueo/visibilidad heredados. P03 muestra hijos del contexto, permite entrar/salir y ejecutar los tres comandos; T01 selecciona/mueve hojas inmediatas. T14 crea solo en raíz. Sin cambios de layout general ni dependencias npm/Rust nuevas. Límites: no edición de capas, no arrastre de grupos desde lienzo ni reparent por drag/drop, no T02 ni nueva geometría, P01 lectura. Ver `tests/aceptacion/v02-anidacion.md`. 76/76 pruebas Node; cuatro pruebas Rust nuevas y smoke de wire escritos, pendientes de ejecución. No se certifica V01/V02/A01.

### v0.0.19

Nuevo `flush-io`: contenedor ZIP almacenado con manifest.json y project.json, SHA-256, validación de esquema/IDs, límite de tamaño, backup `.bak`, temporal sincronizado, reemplazo local y conflicto de fingerprint. Guardado inicial create-only. No hay journal incremental ni autosave. El snapshot mantiene escenas dentro de project.json; blobs embebidos no soportados (se rechazan), referencias externas solo metadata. No existe migración anterior: otras versiones se rechazan. Ver ADR-0007.

Validar primero (Windows; Cargo requiere paquetes):

```cmd
python scripts/verificar.py --core && cargo test -p flush-io && cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe && node scripts/test-persistence-native.mjs target/debug/examples/bridge_host.exe
```

Con el servidor anterior detenido, crear un documento nuevo **en una ruta inexistente**:

```cmd
npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write --new-project prueba.flush
```

Abrir http://127.0.0.1:5173/?engine=write, dibujar, mover y Ctrl+S. Confirmar estado guardado antes de detener servidor. Volver a arrancar:

```cmd
npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write --project prueba.flush
```

El archivo se abre por el host; File > Abrir, Guardar como y cierre multi-documento aún no están conectados. El historial se reinicia al reabrir; los IDs y documento se conservan. Recuperación explícita de una copia previa, tras detener el host:

```cmd
cargo run -p flush-io --example recover -- prueba.flush.bak recuperado.flush
```

El destino debe ser nuevo. Guardar dos veces para disponer de backup. Si queda `.lock` tras caída, comprobar que ningún escritor sigue activo antes de retirarlo. Usar archivos de prueba en disco local NTFS; atomicidad y durabilidad ante fallos físicos no certificadas. No abrir trabajos únicos o importantes hasta validar. 73 pruebas Node pasaron; seis pruebas Rust nuevas y smoke de persistencia escritos, no ejecutados. Sin flag de proyecto sigue fixture efímera; sin engine, mockup offline.

### v0.0.18

T01 selecciona rectángulos raíz visibles y no bloqueados en el orden inverso de pintura. El relleno respeta radios normalizados y matriz afín; el contorno usa SVG `isPointInStroke`. Ctrl/Cmd/Shift + clic alternan selección, arrastrar en vacío o modo Área usa intersección de límites geométricos en escena. Ctrl/Cmd+A y Escape actúan con foco en el lienzo. El arrastre de una selección genera preview local y un único TRF-001 al soltar, con revisión esperada; Escape cancela. P01 muestra propiedades confirmadas de lectura, P03 lista rectángulos visibles por capa raíz, P24 muestra el historial confirmado y permite undo/redo. No se edita la jerarquía ni propiedades directamente. El host de prueba ahora acepta TRF-001 además de creación y undo/redo, solo con escritura optativa. Recompilar `bridge_host` para la proyección ampliada; el cliente rechaza filas del host antiguo. 70/70 pruebas Node; prueba de interfaz en Chromium con una proyección simulada, no con Rust; validación nativa pendiente. No hay snapping de objetos ni persistencia todavía. A01 permanece abierto.

### v0.0.17 (histórico)

`flush-geometry` introduce rectángulo paramétrico (ancho, alto, cuatro radios), componente documental opcional, VEC-003, parche estructural con identidad y orden conservados al rehacer, consulta de contornos/matrices/apariencia, herramienta T14 y preview no persistente. Se mantienen el diseño y arranque offline. 63 pruebas Node pasan; 5 nuevas pruebas Rust y smoke nativo pendientes.

Para validar en Windows:

```cmd
python scripts/verificar.py --core
```

```cmd
cargo build -p flush-engine --features wire --example bridge_host && node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe
```

Detener el servidor previo y arrancar modo de escritura de la fixture:

```cmd
npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write
```

Abrir `http://127.0.0.1:5173/?engine=write`. Seleccionar T14 (Rectángulo), arrastrar y soltar; Shift o Proporción para cuadrado. P02 controla radio, fill/stroke con colores fijos. Escape cancela antes de soltar; Edit → Undo/Redo opera sobre la fixture. SVG presenta únicamente geometría confirmada por Rust. En la v0.0.17 los paneles y pestañas eran mockups; a partir de v0.0.18 se conectan P01/P03/P24 y T01. No hay guardado real. No se ha compilado Rust en el entorno de entrega. No exponer el host de desarrollo a la red.

### v0.0.16 (histórico)

Sesión Rust, consultas de resumen/capas/entidades/inspector/historial y polling de eventos versionados. Contratos TS generados por extracción, adaptador de comunicación y host JSON experimental con fixture. `npm run test:bridge` ejecuta siete pruebas Node (incluye transporte con doble). El host real necesita `cargo build -p flush-engine --features wire --example bridge_host`; comprobar con `node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe` en Windows. Editor optativo de lectura: `npm run dev -- --engine target/debug/examples/bridge_host.exe` y abrir `http://127.0.0.1:5173/?engine=1`. El canvas y los paneles siguen siendo mockups; solo se informa la conexión de la fixture. Ver [API de comandos](docs/api/commands.md). 58/58 pruebas Node pasaron; cinco pruebas Rust nuevas y smoke nativo pendientes. No hay nuevo backend definitivo.

### v0.0.15 (histórico)
Dispatcher sin mutación pública del proyecto, revisión esperada, permisos y contexto proporcionados por host; seis operaciones documentales tipadas, validación DOC-009 y tres operaciones de historial EDT. Parches de propiedades/ajustes, transacción atómica mediante copia de trabajo temporal, historial lineal de 128 entradas con hasta 1024 parches por transacción, preview aislada y revisión monotónica incluso en undo/redo. IDs originales en catálogo, sin declarar aceptación final. La sesión y wire protocol son de v0.0.16. No se implementan aún parches estructurales, journal, geometría ni puente.

**Evidencia:** 51 comprobaciones Node superadas en entorno de entrega; 34 pruebas Rust anteriores superadas por el usuario en Windows en v0.0.14. 12 nuevas pruebas Rust escritas, pendientes de ejecución.

---

## Historial anterior (conservar como referencia)

### FLUSH · v0.0.13 — Types & Math Engine (V01 parcial)

**Versión actual:** `flush-types` y `flush-math` implementados en código; compilación y pruebas Rust pendientes en este entorno. A01 pendiente de mediciones y aprobación. La interfaz permanece como mockup offline.

## Arranque y revisión

- `npm run test:contracts`: comprobación estática de inventario, catálogo y ADR.
- `npm run test:ui`: regresión de interfaz.
- `npm run dev`: editor offline, sin npm install.

Documentos de entrada: [producto](docs/specs/producto.md), [modelo inicial](docs/specs/documento-inicial.md), [catálogo](docs/specs/comandos.json), [flujo V01](docs/flows/v01-rectangulo.md), [equipo](docs/specs/equipo.md), [distribución](docs/specs/distribucion.md), [fixtures](fixtures/README.md), [inventario](docs/PROJECT_STRUCTURE.md). Las 11 ADR de A00 están en `docs/adr/`.

Los 255 comandos son contratos propuestos, no handlers. Los tipos de dominio diferidos y asignaciones individuales deben revisarse antes de implementación; el backend sigue abierto a A01, y no hay evidencia de rendimiento real. El schema Rust y la generación de contratos UI se implementarán después. Próxima iteración: v0.0.14, Document Engine; condicionada a validar los contratos y pruebas del núcleo. A01 aún requiere pruebas y aprobación.

## Historial: v0.0.2 — UI Foundation

Prototipo visual. Ejecutar `npm run dev` sin instalar paquetes. Abrir http://127.0.0.1:5173; recargar tras cambios. Node 20.19+.

Se conserva React 16.0 y TypeScript local, no Vite. ADR-0001 sigue abierta. No hay documento, dibujo, animación, GPU, comandos ni Rust. Valores del inspector, filas y selección son muestras visuales. Las pestañas de workspace muestran estilos; reproducir, crear y borrar capas están deshabilitados. El lienzo vacío es intencional. Sin scroll global; en alturas menores de 920px se pliegan categorías para preservar botones. Destinado a escritorio, zoom de navegador 100%, desde 1024×700.

Rutas del inventario: `apps/editor/src/app/App.tsx`, `layout/Workspace.tsx`, `interaction/Viewport.tsx`, `registries/tools.ts`, `panels/P01-properties.tsx`, `P05-library.tsx`, `P10-timeline.tsx`, `styles/editor.css`, `packages/editor-ui/src/NumberField.tsx`. Los demás controles y ToolBar son subdivisiones propuestas de presentación. No agregan dominios de producto. `docs/PROJECT_STRUCTURE.md` conserva el inventario; `docs/ENGINEERING_SPEC_REVISED.docx` la especificación revisada.

No tratar el estado mock como modelo del documento. El bridge futuro suministrará proyecciones y comandos. `npm run enable:vite` no es necesario ni se ha validado con dependencias descargadas.

## v0.0.3 — V01 mockup de interfaz

Se amplía la presentación, no el motor. Menús File/Edit/Object/Draw/Animation/Rig/Graph/View/Window/Help, pestañas de documentos de muestra, barra contextual P02 con valores por herramienta, P24 historial simulado y barra de estado. P01 incluye transformación, apariencia, selección múltiple y fuentes de propiedad. Las acciones de archivo y de historial solo simulan la interacción; no guardan documentos ni ejecutan comandos reales. Las opciones se mantienen en memoria durante la sesión de navegador. El registro de paneles conserva IDs del inventario. MenuBar, DocumentTabs y StatusBar son subdivisiones de layout, no nuevos motores. La interfaz conserva las dependencias offline de 0.0.2. No ejecutar npm install.

## v0.0.4 — Dock Management (mockup)

Arrastra los tres separadores o enfócalos con Tab y usa las flechas (Mayús: paso mayor; Inicio/Fin: límites). Doble clic restablece el tamaño del separador; Escape cancela el arrastre. Los paneles laterales e inferior se pliegan con sus botones y se restauran desde sus rieles. Las pestañas de cada dock se seleccionan, cierran y reordenan por arrastre o Alt+flechas. Window permite reabrirlas y restablecer la distribución. El botón de enfoque maximiza el lienzo temporalmente sin cambiar preferencias. Los tamaños, pestañas abiertas/orden/selección y plegado se guardan en localStorage (`flush.ui.docks.v1`) por origen del navegador; los datos de documentos no se guardan. Los tamaños se limitan al viewport sin sobrescribir la preferencia cuando cambia la ventana. No hay docking entre regiones ni ventanas flotantes todavía; workspaces siguen siendo muestras y no se guardan por separado hasta v0.0.9. No se ha implementado ningún motor ni añadido dependencias.

Verificación reproducible: `npm run test:ui` ejecuta cinco pruebas de preferencias, tamaños, pestañas y almacenamiento con Node local. Se comprobó además la UI en Chromium con un bundle local aislado (el navegador de pruebas bloquea la navegación HTTP; se usó un sustituto de localStorage para simular la recarga). Resoluciones: 1920×1080, 1648×928, 1440×900, 1366×768 y 1024×700. Arrastre de tres separadores, cancelación, teclado, plegado/restauración, enfoque, reordenación y reapertura de pestañas sin errores JS observados. El servidor offline se comprobó por HTTP por separado; no se hizo typecheck integral ni se probó en Windows.

## v0.0.5 — Scenes & Diagnostics (mockup)

Rutas exactas de V01 en `docs/PROJECT_STRUCTURE.md`: `apps/editor/src/panels/P06-scenes.tsx`, `P26-diagnostics.tsx` y `apps/editor/src/dialogs/ProjectDialog.tsx`. Los paneles se registran y abren mediante Window (también Help > Diagnóstico). P06 está en el dock derecho; P26 en el inferior. Las distribuciones v0.0.4 se mantienen: si los paneles nuevos no aparecen en una distribución guardada, ábrelos desde Window. P06 permite crear, configurar, renombrar, duplicar, ordenar, seleccionar y borrar escenas de ejemplo (no se permite borrar la última). La escena activa se refleja en el breadcrumb; sus datos se separan por pestaña y se pierden al recargar. El diálogo de File > Nuevo / Configuración del proyecto y el botón + de documentos permite introducir nombre, dimensiones, FPS y duración, con presets y validación. En configuración del proyecto, las dimensiones, FPS y duración se aplican a la escena activa. No hay escritura de `.flush` ni conexión con el canvas o la timeline de muestra. El estado de docks sigue siendo la única persistencia local de esta entrega.

P26 presenta FPS, percentiles CPU/GPU, latencia, RAM, caché y logs explícitamente simulados; VRAM real no disponible; dimensiones de docks medidas desde el layout. Gráfica y filtro de logs interactivos. No se ha implementado ningún motor de diagnóstico. El estilo y controles existentes se conservan, sin scroll general; si hace falta, el contenido interno de cada dock se desplaza.

Pruebas: `npm run test:ui` (8 pruebas). Interacciones comprobadas en Chromium con bundle local aislado y localStorage simulado (la navegación HTTP del navegador de prueba está bloqueada), en cinco tamaños de pantalla. Se comprobaron por separado el servidor HTTP y la transpilación de módulos. No se hizo typecheck integral ni se probó en Windows. No instalar dependencias.

## v0.0.6 — Outliner & Hierarchy UI (mockup)

P03 (`apps/editor/src/panels/P03-outliner.tsx`), registrado en el dock derecho y Window → Jerarquía. Árbol de capas, grupos y objetos de ejemplo por documento/escena; filtro por nombre, expandir/plegar, selección Ctrl/Cmd y Mayús, renombrar (F2), visibilidad, bloqueo y solo de capa, orden y reparent con arrastre individual (centro del contenedor = entrar; borde = antes/después). Doble clic en un contenedor para navegar; Escape desde el árbol, flecha superior y breadcrumb para salir. No se permiten ciclos, capas dentro de objetos, objetos en raíz ni mover elementos bloqueados. Las preferencias de docks de versiones anteriores siguen siendo válidas; abrir P03 desde Window si no aparece en el layout guardado.

La jerarquía es una fixture de presentación y solo se conserva durante la sesión. No cambia la geometría, las transformaciones globales, el inspector de propiedades de muestra ni la timeline. El canvas sigue vacío; el breadcrumb y el conteo reflejan la navegación de P03. Las operaciones de contenido marcan el documento de muestra como modificado; no generan transacciones de historial real. V02 del inventario implementará `hierarchy.rs` y `hie.rs` con los contratos definitivos del motor. Sin dependencias adicionales.

## v0.0.7 — Navigator & Alignment (mockup)

Rutas del inventario V02: `apps/editor/src/panels/P09-align-distribute.tsx` y `P25-navigator.tsx`. Se reutilizan Workspace, Viewport, P02, session y registro de paneles. Abrir desde Window → Alinear y distribuir / Navegador. P09 opera sobre tres rectángulos de prueba aislados: seis alineaciones, referencia selección/escena/objeto clave, distribución por eje, distancia automática o fija y orden espacial/inverso. Distribuir con objeto clave se deshabilita; no modifica contenido ni historial.

P25, P02, barra de estado y viewport comparten la vista por documento/escena (solo memoria de sesión). 100 % significa encuadre inicial, no escala física 1:1; zoom 10–400 %, rueda con anclaje al cursor o centro, Mano/arrastre o botón medio, Space+arrastre con foco en lienzo, Rotar vista/arrastre horizontal o campo de ángulo, botón Encuadrar para restaurar zoom, giro y centro sin borrar guías. Miniatura: clic/arrastre y flechas para desplazar el centro, polígono del área visible. Reglas, cuadrícula y guías se alternan en el viewport, P25 o View. Las reglas no tienen graduación durante giro. Guía: arrastra desde una regla, utiliza T36, arrastra una guía existente o crea/edita/elimina guías desde P25. Escape cancela un gesto en el viewport o miniatura. Snapping de guías a cuadrícula visible y otras guías visibles, con tolerancia en píxeles de pantalla; el ajuste de objetos, vértices, ángulos y pivotes sigue pendiente. La cuadrícula visual reduce densidad cuando no cabe el paso indicado. El viewport refleja la relación de aspecto de la escena, sigue vacío y usa solo SVG de presentación; no es el backend gráfico definitivo. No se crea un motor ni se escriben archivos .flush. No hay persistencia documental ni nuevas dependencias. La inercia de Mano sigue siendo una opción de muestra. Las guías y vista se pierden al recargar; las preferencias de docks anteriores se conservan.

Pruebas: `npm run test:ui` (18 pruebas); se comprobaron transpilación de 30 módulos, interacciones de vista, guías, zoom, paneo, cancelación, separación por documento y alineación en Chromium mediante un bundle local aislado y almacenamiento simulado. Cinco resoluciones sin scroll general, desde 1024×700 hasta 1920×1080. El contenido de paneles puede desplazarse internamente. No se realizó un typecheck integral ni pruebas directas en Windows.

## v0.0.8 — Timeline & Graph Editor (mockup)

Rutas del inventario V03: `apps/editor/src/panels/P10-timeline.tsx` y `apps/editor/src/panels/P12-graph-editor.tsx`. Se amplía `stores/session.ts` con fixtures temporales de presentación aisladas por escena y documento. P10 y P12 comparten playhead, track activo, claves seleccionadas y valores de muestra. Abre P12 desde Window > Editor de curvas o el botón de curvas de la timeline. Los docks guardados anteriormente pueden requerir abrir P12 manualmente.

P10: tracks desplegables, clic para seleccionar, Ctrl/Cmd para alternar claves, Shift para rangos, arrastre del ruler (Shift arrastra un intervalo), doble clic para insertar clave de ejemplo, menú contextual, Supr, playback de muestra, rango, loop, zoom temporal y FPS de escena. Los frames se presentan en bloques de hasta 120 para evitar crear 100000 celdas; cambia bloque con las flechas o el campo de fotograma. Auto-key y onion skin son indicadores, no efectos reales. P11 continúa como placeholder.

P12: selección de propiedad, curvas de ejemplo lineales/step/Bézier, edición de tiempo y valor de claves, puntos y tangentes arrastrables (Escape cancela), escalado, encuadre y desplazamiento de la gráfica. Las curvas superpuestas usan sus valores numéricos de muestra, no una escala física común. Las claves no afectan al canvas, al inspector documental ni al historial. Los cambios temporales no se guardan al recargar; no se implementa el motor de animación, evaluación racional ni exportación. El arrastre usa eventos de ratón por compatibilidad con la edición offline. Sin dependencias adicionales.

Validación: `npm run test:ui` (22 pruebas) y comprobación de la UI compilada de forma aislada en Chromium a cinco resoluciones. No es una prueba de rendimiento del motor, un typecheck integral ni una validación directa en Windows.

## v0.0.9 — Workspace & Interaction Foundation (mockup)

Seis espacios (Dibujo, Animación, Rig, Composición, Escena y Scripting); los dos últimos están en el menú superior de más espacios. Cada uno tiene orden de grupos de herramientas, pestañas activas/abiertas, tamaños y plegado propios. Window permite abrir los paneles ya implementados, muestra los pendientes de cada espacio y restablece únicamente la distribución activa. Las preferencias se conservan en `flush.ui.workspaces.v1`; la distribución anterior se migra al espacio Animación. Los documentos y escenas de muestra no se serializan. El modo enfoque sigue siendo temporal.

Edit > Preferencias / Atajos: escala de controles 90/100/110%, densidad compacta/cómoda, atajos globales activables y resaltado de región enfocada. El cambio se aplica y guarda inmediatamente; Restablecer restaura preferencias visuales, no documentos ni layouts. La escala afecta controles principales, no es un zoom global ni modifica las coordenadas del canvas. Atajos Ctrl/Cmd+N/S/Z/Y, Ctrl/Cmd+Shift+Z/F; en lienzo/herramientas: V/A/Q/R/L/P/N/B/E/O/T/H/Z y 0 (encuadrar). Los campos editables y diálogos se excluyen del despacho global; los paneles conservan sus atajos locales. Clic derecho en lienzo abre opciones de navegación. Los atajos aún no son reasignables individualmente. La barra de estado muestra la región enfocada en pantallas amplias. Los atajos de archivo/historial operan solo sobre muestras; los paneles futuros quedan deshabilitados.

Rutas: `apps/editor/src/layout/Workspace.tsx`, `stores/session.ts`, `styles/editor.css`, las subdivisiones existentes `MenuBar.tsx`, `ToolBar.tsx`, `StatusBar.tsx` y `interaction/Viewport.tsx`. Sin rutas arquitectónicas nuevas ni dependencias. EXP-007/008/009 son referencias del inventario; no son comandos implementados del motor. A00/A01 siguen pendientes.

Validación: `npm run test:ui` (26 pruebas). Prueba de seis layouts independientes, preferencias, migración y teclas; Chromium con bundle local aislado, almacenamiento simulado y cinco tamaños de pantalla sin scroll general. No typecheck integral ni Windows. No ejecutar npm install. La interfaz sigue siendo un prototipo offline, no el backend definitivo.

## v0.0.11 — Technology Lab (A01, preparación)

El editor offline permanece intacto: `npm run dev` no requiere instalar nada. `npm run test:lab` verifica fixture, generador, percentiles y contrato Canvas2D; `python scripts/verificar.py` ejecuta regresiones disponibles. Los cuatro prototipos viven en `apps/playground/` y requieren sus propias dependencias, por separado. Ver `benchmarks/lab/protocolo.md` y las instrucciones de cada candidato. Las versiones de dependencias son propuestas; Cargo.lock y lockfiles npm se generan cuando se resuelve la instalación. No hay mediciones de rendimiento reales ni elección de backend. El renderer headless, PNG de referencia revisado y cierre de ADR-0001 pertenecen a v0.0.12. Los auxiliares common, build.rs, main.tsx, index.html, vite.config.ts y configuración de host son archivos necesarios para los laboratorios, no nuevas capas de producción.

Validación de esta entrega: 26 pruebas UI, 9 contratos y 5 laboratorio superadas; transpilación sintáctica de 8 archivos TS/TSX de laboratorio y HTTP del editor. No se compiló Rust, Tauri, Electron ni el bundle Vite completo; no hay Cargo.lock generado ni lockfiles npm de los candidatos. No se mide la GTX 1050 desde este entorno. El motor y la interfaz offline siguen independientes.

## v0.0.12 — Render Foundation (A01, parcial)
El editor offline permanece como mockup. Se incorpora `engine/crates/flush-render` al workspace Rust: `plan.rs` valida y representa una lista ordenada de rectángulos opacos alineados a píxel; `headless.rs` implementa clipping, rasterización CPU RGBA8 y PNG sRGB sin GUI, y `examples/headless.rs` es el ejecutable de laboratorio. Este es un subconjunto de referencia, no el renderer interactivo final. La implementación Rust requiere toolchain y dependencias serde/serde_json/png; todavía no se compiló en el entorno de entrega. No se ha generado Cargo.lock.

- `npm run test:render`: verifica la imagen baseline y el generador/comparador independiente Node. `npm run render:reference`: compara baseline contra el fixture sin reescribirlo.
- `cargo test -p flush-render`: pruebas Rust pendientes de ejecución. `cargo run -p flush-render --example headless -- fixtures/lab/escena-base.json target/escena-base.png 1000 0 static`: exporta PNG; requiere una ruta de salida nueva. `node scripts/render-reference.mjs --compare target/escena-base.png`: compara píxeles contra la referencia. `python scripts/verificar.py --native` integra tres comparaciones Rust y pruebas nativas. Cargo puede resolver dependencias de todo el workspace.
- ADR 0010, 0012, 0014, 0016, 0019, 0024 y 0025 redactadas como propuestas; ADR 0001 actualizada sin elección definitiva. `resultados.csv` sin datos inventados. Shader WGSL productivo condicionado a selección del backend. A01 sigue abierto; no es una certificación de rendimiento.
- Los auxiliares `examples/headless.rs`, `scripts/render-reference.mjs` y `scripts/test-render.mjs` son entradas de laboratorio/pruebas, no nuevos dominios de producto. No se modificó lógica de interfaz; se actualizó indicador de versión. No requiere npm install para ejecutar editor o pruebas Node.


## v0.0.13 — Types & Math Engine (V01 parcial)
Ocho rutas previstas por el inventario. `flush-types`: IDs de 128 bits separados por tipo, hexadecimal canónico de 32 caracteres (nil rechazado), direcciones de entidad/instancia/propiedad, identificadores nominales validados, handle generacional transitorio, 15 esquemas V01 con tipos, defaults, unidades, rangos, flags, invalidaciones, fuentes y modos. `flush-math`: vectores f64, matriz afín de seis coeficientes `[a,b,c,d,tx,ty]`, orden `T(pos) T(pivot) R Ky Kx S T(-pivot)`, inversa normalizada, preservación del pivote y reparent de matrices sin descomposición, bounds AABB, conversión vista/escena, zoom anclado y DPR. Eje Y abajo; grados solo en UI futura. Singularidad/casi singularidad de inversa por determinante normalizado <= 1e-12; tolerancia inicial de prueba 1e-9 relativa; propuestas sujetas a revisión. Se permite escala cero como dato de matriz directa pero no invertirla. `depth` se conserva como dato finito, no proyección 3D. Bounds geométricos no incluyen stroke, curvas, máscaras ni efectos. No se implementa asignación de IDs, persistencia/serde, registro de extensiones, resolución de referencias, evaluator, fuentes avanzadas, ni bridge generado. Los operadores de propiedades describen capacidades futuras, no son ejecutores; Paint admite None/Solid inicialmente. El formato definitivo y validación de relaciones corresponden a v0.0.14 y ADR-0007/0019. No se modifica la interfaz salvo etiqueta de versión.

- `npm run test:contracts` incluye dos comprobaciones estáticas adicionales de rutas/IDs de propiedades. `python scripts/verificar.py` ejecuta todas las pruebas Node disponibles.
- `npm run test:core` o `python scripts/verificar.py --core` ejecuta las regresiones Node y compila/prueba ambos crates mediante `rustc` sin resolver dependencias externas del workspace. Requiere Python y Rust 1.90.0 instalado según rust-toolchain.toml. `cargo test -p flush-types -p flush-math` es otra opción, pero Cargo puede resolver dependencias del workspace. El modo `--native` ejecuta también las pruebas del núcleo.
- Se incluyen 20 casos unitarios Rust (6 tipos, 14 matemáticas), incluido un barrido determinista de 512 transformaciones. No ejecutados en el entorno de entrega por falta de rustc. No confundir con las pruebas Node. No se genera Cargo.lock artificialmente. A01 y ADR pendientes permanecen abiertos; el código no se conecta al editor de muestra.
- Próxima versión: v0.0.14 — Document Engine. No iniciar integración productiva sin validar este núcleo.

## v0.0.14 — Document Engine (V01 parcial)

Siete rutas del inventario: `flush-document` (Cargo.toml, lib.rs, project.rs, entity.rs) y `flush-assets` (Cargo.toml, lib.rs, registry.rs). Modelo autoritativo Rust con proyecto, composición, capa, entidad, componentes nativos Transform/Appearance, referencias a recursos y extensiones opacas. IDs monotónicos por proyecto, FPS/duración racionales, orden explícito, validación iterativa de jerarquía, rechazo de referencias ausentes y bloqueo heredado. Las operaciones iniciales crean escenas, capas y entidades, registran recursos y editan propiedades soportadas. No hay dispatch, historial, geometría, tracks, símbolos, operaciones de anidación ni bridge. La UI sigue siendo mockup. `ProjectSnapshot` es una copia separada; `snapshot-json` habilita serde/serde_json y un round-trip de desarrollo (no el contenedor .flush ni una garantía de migración).

- `npm run test:core`: regresiones Node y pruebas Rust sin resolución de paquetes externos mediante rustc, excluyendo JSON. Requiere Python, Rust 1.90.0 y linker del host. `npm run test:document` es un alias.
- `cargo test -p flush-document -p flush-assets`: comprueba también JSON con el feature por defecto; Cargo puede resolver dependencias del workspace y requiere acceso a crates.io.
- `python scripts/verificar.py --native`: también comprueba renderer y candidatos nativos y compara PNG. Ejecutar los cuatro candidatos en el hardware real según sus README; guardar resultados de tres repeticiones de cada configuración en benchmarks/lab. A01 sigue abierto.
- No se requiere npm install para el editor. Compilación Rust y pruebas nativas no ejecutadas en el entorno de entrega; no se genera Cargo.lock artificialmente.
