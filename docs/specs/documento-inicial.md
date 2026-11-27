# FLUSH · Modelo inicial y contratos del documento

**Estado: propuesta A00.** Los módulos independientes `flush-types` y `flush-math` se han redactado en v0.0.13; su compilación está pendiente de evidencia. En v0.0.14 se redactan flush-document y flush-assets; compilación pendiente. El modelo de escenas, capas, entidades y metadatos de recursos ya tiene código; los dibujos, símbolos, tracks y comandos siguen pendientes. Los tipos siguientes son contratos lógicos; representación binaria/serialización final e integración se fijan en ADR-0007/0019. La UI existente no es fuente de verdad. Referencias: §§02–06, 09 y 27 de la especificación.

## 1. Autoridad y capas
| Capa | Responsabilidad | Restricción |
|---|---|---|
| L0 Dominio | IDs, tipos, tiempo, matemáticas, esquema | Sin GUI ni GPU |
| L1 Motores | Geometría, raster, animación, rig, grafo, render, audio | No leen estado visual de React |
| L2 Aplicación | Comandos, transacciones, consultas, sesión, evaluación | Único escritor del documento |
| L3 Interacción | Herramientas, gestos, foco, snapping, hit-test | Invocan comandos; preview transaccional |
| L4 Presentación | Inspector, docks, timeline, viewport | Proyecciones de lectura y estado UI |
| L5 Producción | Workspaces, exportación, flujos, runtime | Reutilizan contratos inferiores |
| L6 Plataforma | IO, adaptadores, SDK, distribución, pruebas | Dependencias explícitas, versionadas |

**Flujo de datos**
```
Input / UI / script → CommandDispatcher → Transaction → Document
                                           ↓            ↓
                                    History / Journal  Revision
                                                        ↓
                                     Evaluator → RenderPlan → GPU
                                                        ↓
                                        Events / Queries → UI
```

El documento autoritativo vive en una única instancia Rust por proyecto abierto, nativa o WASM según ADR-0001. React/Zustand, si se elige, conserva solamente vistas derivadas, preferencias y sesión UI. Un actor de documento serializa escrituras; workers operan sobre snapshots inmutables con revisión. Ningún resultado obsoleto puede sobrescribir una revisión nueva. El renderizador consume datos derivados y no modifica el documento. El motor no depende de un framework UI.

Se separan documento persistente, sesión (foco, selección, playhead, navegación), datos evaluados, cachés descartables y estado de simulación. Las consultas pueden ser paginadas; las suscripciones emiten deltas y revisión. Ante un salto de revisión, la UI solicita snapshot de su proyección. El transporte de imágenes por Base64/IPC en cada frame queda prohibido.

**Regla de dependencias:** los tipos de dominio se compilan hacia arriba; los algoritmos reciben entradas explícitas; los adaptadores de plataforma implementan interfaces; el orquestador integra servicios sin convertirlos en un monolito.

## 2. Entidades y cardinalidades
| Tipo | Identidad y relaciones |
|---|---|
| Project | ID, esquema, recursos, composiciones, ajustes |
| Composition | Contenedor con tamaño, duración, FPS, árbol y tracks; escena raíz o definición de símbolo |
| Layer | Contenedor organizativo ordenado; tipo grupo, dibujo, audio o cámara; visibilidad, bloqueo, solo, máscara |
| Entity | Objeto espacial en una composición; padre espacial opcional; pertenece a una capa |
| Element | Recurso que agrupa variantes Drawing; puede compartirse |
| Drawing | Recurso con subcapas artísticas y contenido vector/raster |
| ArtLayer | Line Art, Color Art, Underlay, Overlay; orden y visibilidad propios |
| Symbol | Recurso que referencia una composición reutilizable |
| Instance | Entidad con referencia a Symbol, mapa temporal y overrides |
| ExposureTrack | Propiedad discreta de una entidad de dibujo, restringida a su Element |
| Exposure | Intervalo [inicio, fin) con DrawingId o vacío explícito |
| PropertyTrack | Curva temporal dirigida a una dirección de propiedad |
| Asset | Recurso tipado, ID, hash, origen, metadatos y dependencia |

**Invariantes:** la jerarquía espacial es acíclica; una entidad tiene una sola capa propietaria; el orden de capa determina composición, el orden local de hijos determina apilado dentro de ella. El padre espacial no cambia la capa implícitamente; mover entre capas es operación explícita. Una capa puede contener varios objetos; crear un dibujo animado genera una entidad con Element y exposición. Las filas de Timeline proyectan capas, entidades y tracks; una columna X-Sheet proyecta un ExposureTrack, no otro modelo persistente.

El motor distingue un dibujo compartido de una exposición que lo usa. Editar un Drawing modifica sus referencias; duplicarlo para un nuevo fotograma crea otro ID. Crear exposición no duplica geometría. Eliminar recursos referenciados exige reemplazo, desvinculación válida o rechazo. Las referencias de símbolos recursivas se rechazan antes de confirmar una transacción.

**Caso de aceptación:** una capa contiene dos entidades, una con boca de cinco dibujos y otra con cejas. Ambas tienen tracks de rotación independientes; editar un dibujo de boca actualiza sus exposiciones sin alterar cejas ni duplicar recursos.

## 3. Identificadores y propiedades
IDs persistentes opacos de 128 bits; handles densos generacionales solo en ejecución. Nunca se persisten offsets de memoria ni índices de GPU. Una dirección de objeto evaluado incluye composición raíz, ruta de instancias y EntityId; un PropertyAddress añade ComponentTypeId y PropertyId. Los subelementos geométricos tienen IDs estables mientras sobreviva su topología; las operaciones que la cambian devuelven remapeo o invalidación de selección.

```
EntityAddress { root, instance_path: [InstanceId], entity }
PropertyAddress { target: EntityAddress, component, property }
Entity { id, layer_id, parent_id?, components }
PropertySpec { id, kind, default, units, range?, flags,
               interpolation, combine_modes, invalidation }
```

Componentes nativos tipados: Transform, Appearance, Vector, Raster, Text, Drawing, SymbolInstance, AnimationBindings, Skeleton, Deformers, Material, Emitter, Camera y Audio. No todos son compatibles entre sí: el registro de tipos valida cardinalidad, requisitos y exclusiones. Extensiones usan namespaces, esquema versionado y almacenamiento opaco preservable; su código no modifica memoria interna. Los componentes desconocidos deben sobrevivir apertura/guardado aunque no puedan evaluarse.

**Esquema de propiedades:** tipo, valor por defecto, unidad, rango y precisión UI, editable/animable/conectable, lectura exclusiva, modos de interpolación, dependencia y clase de invalidación. Tipos: scalar, boolean, enum, string, color, vec2/3/4, angle, matrix, asset-ref, entity-ref, path, curve, list y estructura registrada. Animación discreta para IDs y enums, interpolación definida por tipo para números y vectores; no se interpolan matrices arbitrarias sin contrato.

Una sola fuente de verdad en Rust genera contratos UI (evaluar ts-rs/specta si se usa TypeScript), metadatos y fixtures. CI falla ante divergencias. Nombres visibles traducibles no son identificadores.

**Aceptación:** dos instancias del mismo personaje permiten seleccionar ojos distintos; un override modifica solamente una; al editar la definición se actualizan las demás salvo sus overrides. Guardar/reabrir mantiene identidades.

## 4. Coordenadas y dominios
Unidades de documento: unidades lógicas equivalentes a px a escala 1; origen de composición superior izquierdo, +X derecha, +Y abajo, rotación positiva visual horaria. Z positivo hacia el espectador; cámara ortográfica por defecto. Documento y geometría en f64; renderer usa f32 relativo a cámara/origen local cuando sea apropiado. ADR-0003 debe fijar convención de matrices y orden antes de V01.

Convención propuesta con vectores columna: M_local = T(pos) · T(pivot) · R · K · S · T(-pivot). M_world = M_parent · M_local. Las dimensiones mostradas son bounds derivados; el inspector distingue modificar primitiva de aplicar escala. Reparent conservando mundo: M_new = inverse(M_parent_new) · M_world_old. Matrices singulares: rechazar inversión, ofrecer reparación explícita; no producir NaN. Mantener una representación afín exacta si la descomposición es ambigua. Cambiar pivote conserva apariencia por defecto.

| Espacio | Uso |
|---|---|
| Screen / Viewport | Eventos físicos, DPR, cámara de edición |
| Scene / Parent / Local | Transformaciones globales, relativas, objeto |
| Geometry / Deformed | Fuente editable y resultado de modificadores |

| Dominio | Selección y comportamiento |
|---|---|
| Object / Layer | Entidades, capas; multiselección y orden |
| Geometry / Mesh | Vértices, segmentos, regiones, aristas, caras |
| Raster / Text | Máscara de píxeles, rango de caracteres |
| Timeline / Keyframe | Celdas, exposiciones, rangos, puntos/tangentes |
| Graph / Rig | Nodos, puertos, conexiones, huesos, controles |
| Asset | Recursos y definiciones |

El dominio activo y el foco determinan Delete, copiar, pegar y Ctrl/Cmd+A. Se conserva selección de otros dominios donde sea útil; ninguna operación borra objetos si el foco está en un campo de texto. Contextos: escena, grupo, símbolo (definición o edición de instancia permitida), geometría, rig, raster, texto. Doble clic entra según tipo, Escape cancela gesto antes de salir, breadcrumb navega antecesores. Hit-test usa índice espacial, orden visual, tolerancia en píxeles, bloqueo y modo de selección (fuente vs deformado).

## 5. Tiempo y precedencia
Tiempo persistente racional reducido con numerador entero firmado y denominador positivo; operaciones checked (intermedios amplios) y límites de archivo. FPS racional (p. ej. 24000/1001). La UI presenta frames enteros desde 1; el motor usa índice desde 0 y t = frame/fps. Keyframes admiten subframes, exposiciones se alinean a frames de su composición. Intervalos semiabiertos evitan dobles exposiciones; huecos son transparentes. Una acción de retiming decide explícitamente si preserva segundos o índices.

| Tipo | Semántica |
|---|---|
| Exposure | Hold de un DrawingId hasta fin de intervalo |
| Keyframes | Step, linear, Bézier/Hermite según tipo; extremos mantienen valor |
| SymbolTime | t_local = (t_parent - start) × rate + offset; loop, once/clamp, fixed; negativo definido |
| Simulation | Paso fijo, semilla, checkpoints; seek desde checkpoint o reinicio |
| Playback | Reloj monotónico; audio maestro cuando activo; puede omitir presentación, no estados necesarios |

La dirección de propiedad incluye ruta de instancia. Orden inicial normativo: valor authored (constante o track) → override de instancia (si autorizado) → fuentes conectadas/expresiones/controladores en orden explícito → restricciones espaciales → valor evaluado. Cada fuente tiene operador replace, add, multiply o blend si el tipo lo admite. No hay prioridad implícita por orden de creación. Conexiones forman dependencias tipadas; los resultados de constraints alimentan el grafo solo a través de puertos definidos, sin ciclos algebraicos accidentales.

Auto-key: si está activo, la edición de propiedad animable crea/actualiza keyframe en tiempo local; si no, modifica la fuente base únicamente cuando editable. Si la propiedad es conducida por una conexión, inspector muestra valor evaluado y fuente; para modificar se edita el driver, se crea override permitido o se desconecta con confirmación. Nunca se escribe silenciosamente el resultado evaluado.

**Aceptación:** una composición a 24 fps referencia símbolo a 30 fps con velocidad 1/2; el seek a un subframe coincide con exportación y no cambia datos authored. Evaluación sin estado reproducible sin recorrer frames anteriores; simulación declara explícitamente su coste de seek.

## 6. API y transacciones
```
CommandEnvelope { id, request_id, expected_revision?, payload }
CommandResult { revision, events, changed_addresses, diagnostics }
DocumentTransaction { forward_patch, inverse_patch, invalidations }
EngineApi { dispatch, begin, preview, commit, cancel,
            query, subscribe, evaluate, export, cancel_job }
```

Los comandos declaran schema de payload, categoría, requisitos de contexto, permisos y undoable. Validación autoritativa en motor antes de mutar. Patch tipado con operaciones SetProperty, Insert/RemoveEntity, Reparent, ReplaceRange, ReplaceGeometry, TileDelta y equivalentes; inverso construido con preimagen antes de confirmar. Una transacción atómica incluye múltiples cambios, validación de invariantes y una revisión; errores no dejan modificaciones parciales.

Gestos: Idle → Armed → Dragging/Editing → Commit o Cancel. Captura de puntero, cancelación por Escape, pointercancel, pérdida de foco o cierre del documento. Preview sobre overlay/estado transitorio, no journal por movimiento; commit produce una entrada undo. Un stroke se consolida por tiles o segmentos. Undo/redo usa patches validados, restablece referencias y emite invalidaciones; nueva edición elimina rama redo. Historial por documento, límite de memoria con snapshots y descarte de entradas antiguas comunicado al usuario.

Tipos de comando: D (documental, undoable salvo excepciones IO), S (sesión/foco/selección), V (vista), P (playback), J (trabajo externo cancelable), A (administrativo). Solo D modifica contenido; undo/redo son operaciones especiales. Los IDs del catálogo son estables aunque cambien traducciones o UI. Comandos de edición genéricos despachan por dominio. Errores estructurados: InvalidPayload, InvalidContext, StaleRevision, Locked, MissingResource, Cycle, Unsupported, BudgetExceeded, Cancelled, IoError.

**Ejemplo de criterio:** TRF-001 mueve N objetos en espacio escena, respetando bloqueo y padre; preview no persiste, commit crea patch inverso; cancelar deja hash intacto; undo restaura matrices, orden y recursos. Reparent mantiene mundo según ADR-0003. Trabajo de export usa snapshot y no bloquea cambios del editor.

## 7. Esquema lógico inicial (notación de contrato, no API compilada)
Los tipos `Id<T>` son opacos, no intercambiables aunque tengan igual representación. `Rational` guarda enteros exactos (propuesta: representación decimal string en JSON para no perder bits en JS). Las colecciones tienen orden explícito cuando es semántico; IDs únicos por espacio de tipo y proyecto, referencias resolubles, no reutilizar al borrar. Las composiciones de símbolo y escena comparten tipo pero no ownership. Los valores finitos se validan antes de editar y leer. `?` significa campo opcional; `| null` significa ausencia explícita. `Map` tiene claves por ID; `Vec` mantiene orden.

```text
Project { id: ProjectId, schemaVersion: uint, name: String,
  sceneOrder: Vec<CompositionId>, compositions: Map<CompositionId,Composition>,
  assets: Map<AssetId,Asset>, elements: Map<ElementId,Element>,
  drawings: Map<DrawingId,Drawing>, symbols: Map<SymbolId,Symbol>, settings: ProjectSettings }
Composition { id, name, kind: Scene | SymbolDefinition, width, height,
  fps: PositiveRational, duration: Rational, layerOrder: Vec<LayerId>,
  layers: Map<LayerId,Layer>, entities: Map<EntityId,Entity>,
  propertyTracks: Map<TrackId,PropertyTrack>, exposureTracks: Map<TrackId,ExposureTrack> }
Layer { id, name, kind: Group|Drawing|Audio|Camera, parentLayer: LayerId|null,
  orderedChildLayers: Vec<LayerId>, orderedRootEntities: Vec<EntityId>,
  visible: bool, locked: bool, solo: bool, mask?: EntityAddress }
Entity { id, name, layerId, parentId: EntityId|null,
  orderedChildren: Vec<EntityId>, components: ComponentMap }
Element { id, name, drawingIds: Vec<DrawingId> }
Drawing { id, name, artLayers: Vec<ArtLayer> }
ArtLayer { id, kind: Underlay|ColorArt|LineArt|Overlay, visible, locked, content: Vec<GeometryOrRasterRef> }
Symbol { id, compositionId }
InstanceComponent { symbolId, timeMapping: SymbolTime, overrides: Map<PropertyAddress,PropertyValue> }
ExposureTrack { id, target: EntityAddress, elementId, exposures: Vec<Exposure> }
Exposure { id, start: Rational, end: Rational, drawingId: DrawingId|null }
PropertyTrack { id, address: PropertyAddress, keys: Vec<Keyframe> }
Keyframe { id, time: Rational, value: PropertyValue, interpolation, tangents? }
Asset { id, type, hash, origin, metadata, dependency? }
Transform { position: Vec2, depth: f64, pivot: Vec2, rotation: f64, scale: Vec2, skew: Vec2 }
Appearance { fill: Paint, stroke: StrokeSpec, opacity: f64, blendMode: BlendMode, visible: bool }
Vector { source: Rectangle | Path | OtherPrimitive, modifiers: Vec<Modifier> }
Rectangle { width: f64, height: f64, radii: [f64;4] }
Session { projectId, rootComposition, editContext, selectionByDomain, activeDomain,
  focusedPanel, playhead, view, activeTool, revisionSeen }
```

Precisiones propuestas para implementación V01: la posición se mide desde origen local de la primitiva; ancho/alto positivos, radios en orden TL/TR/BR/BL, no negativos, normalización proporcional si exceden los lados; ancho/alto de rectángulo authored no son bounds de selección. Duración de composición en segundos racionales; `duration` de DOC-001/ProjectSettings expresa frames y se convierte exactamente con FPS. `rootComposition` es sesión, no propiedad de escena. `layerOrder` enumera capas raíz; hijos solo en `orderedChildLayers`. Cada entidad aparece una vez en el orden de raíces de capa o en hijos del padre; inicialmente padre e hijo comparten composición y capa. Un movimiento entre capas mueve subárbol o se rechaza si rompe ownership. Es una restricción propuesta para V01/V02, no resultado medido.

### Matriz mínima de propiedades V01 (nombres técnicos propuestos)
| ID de propiedad | Tipo / valor inicial | Unidad | Fuente / invalidación |
|---|---|---|---|
| transform.position | Vec2 (0,0) | unidad lógica | editable, animable; world/bounds |
| transform.depth | f64 0 | unidad lógica | editable, animable; composición |
| transform.rotation | f64 0 | grados UI (radianes internos) | editable, animable; world/bounds |
| transform.scale | Vec2 (1,1) | ratio (% UI) | editable, animable; world/bounds |
| transform.skew | Vec2 (0,0) | grados UI | editable, animable; world/bounds |
| transform.pivot | Vec2 (0,0) | local | editable, animable; world/bounds |
| vector.rectangle.width / height | f64 positivo; creación explícita | unidad lógica | editable, animable; geometría |
| vector.rectangle.radii | Vec4 (0,0,0,0) | unidad lógica | editable, animable; geometría |
| appearance.fill | Paint solid / none | color tipado | editable, animable según tipo; material |
| appearance.stroke | StrokeSpec | lógico | editable; campos animables según schema; geometría/material |
| appearance.opacity | f64 1, [0,1] | ratio | editable, animable; composición |
| appearance.blendMode | enum normal | — | editable, discreta; composición |
| appearance.visible | bool true | — | editable, discreta; composición |
| bounds.world | Bounds | lógico | solo lectura, derivado |

V01 muestra fuentes futuras como no disponibles. La edición de propiedades se dirige a su fuente authored, nunca al valor evaluado. El registro Rust será la fuente de contratos generados; esta tabla y `comandos.json` son insumos de diseño, no una segunda implementación. Extensiones deberán conservar datos desconocidos con namespace y versión.

## 8. Payloads, errores y límites
`comandos.json` contiene el IDL de campos requeridos/opcionales, enums, arrays, clases y permisos. Tipos avanzados marcados `pending-definition` requieren contrato antes de su hito. No usar objetos JSON arbitrarios como sustitución. V01: comprobar IDs, referencias, tipos, límites numéricos, tamaño de arrays, permisos, contexto, revisión, bloqueo y variantes permitidas. Los límites cuantitativos de memoria/tamaño se fijan en A01/ADR-0007. `expected_revision` obligatoria para mutación de sesión abierta cuando la acción proviene de una proyección anterior; no para consultas independientes.

Ejemplo TRF-001 (IDs ilustrativos; sin ejecutor):
```json
{"id":"TRF-001","request_id":"move-1","expected_revision":7,"payload":{"targets":[{"root":"00000000000000000000000000000001","instance_path":[],"entity":"00000000000000000000000000000002"}],"delta":{"x":20,"y":0},"space":"scene"}}
```
Si el objeto está en X=100, commit produce X=120 y revisión 8; forward/inverse conservan representación completa de transformación. Undo crea revisión 9 con X=100 sin agregar entrada de edición al historial. Preview/cancel no escriben revisión. IDs de request son de correlación de sesión, no EntityId. Si una respuesta corresponde a revisión 7 y sesión ya está en 8, se ignora o se vuelve a consultar.

## 9. Persistencia desde primer modelo
La primera implementación de `project.rs`/`entity.rs` tendrá prueba round-trip (antes de completar IO). ADR-0007 cierra contenedor, migraciones, límites y journal. Nunca serializar handles, vistas, caches, historial simulado, GPU, selecciones de muestra o estado React como documento. No se generarán `.flush` falsos en A00.

## 10. Puertas de revisión
ADR-0002/0003/0004/0005/0006/0008/0009/0011/0017/0018 cubren invariantes. A01 define backend, memoria y transporte. V01 valida primera serialización y flujo; V02 reparent; V03 tiempo racional. Los tipos diferidos no son implementaciones aprobadas. Cualquier cambio incompatible requiere actualizar registros, migraciones y tests.

## Implementación incremental v0.0.14

`Project` encapsula el snapshot lógico y expone consultas de solo lectura; las mutaciones iniciales validan antes de editar. El asignador monotónico de 128 bits es local al proyecto (ProjectId se suministra externamente; la identidad fuera del proyecto incluye su ID). El contador se conserva al restaurar snapshots y no deberá retroceder con undo. `Layer` tiene orden explícito, `Entity` tiene pertenencia y padre espacial separados. La validación iterativa comprueba alcance único, relaciones recíprocas y ciclos sin recursión. `AssetRegistry` registra hash declarado, origen y metadatos; verificar bytes y empaquetar corresponde a IO. Las extensiones opacas tienen límites y namespaces. `PositiveRational` representa FPS y duración positiva, no el tiempo firmado de animación. El feature `snapshot-json` serializa un snapshot de desarrollo con IDs hexadecimales y contadores decimales como cadenas. No es `.flush`, no es persistencia atómica, no incluye recursos binarios ni migraciones. La representación afín exacta y operaciones de reparent se integran en V02; no se implementan aún.
