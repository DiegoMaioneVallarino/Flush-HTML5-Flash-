# Engine Bridge · protocolo experimental 1 (v0.0.17)

Rust mantiene la fuente de verdad. `Session` posee un `Dispatcher`; `&mut self` serializa mutaciones en un único propietario. El transporte productivo está pendiente de ADR-0001. El host de desarrollo usa una fixture desechable (no abre documentos de usuario), una línea JSON por petición y una por respuesta. Sin base64 de imágenes. El servidor HTTP opcional es de lectura por defecto; escritura de fixture exige flag explícito. Los paneles siguen siendo mockups.

## Contrato

`request_id` y `session`: hex de 32 caracteres; `project`, `composition`, `entity`: IDs persistentes hex. `revision`, `expected_revision`, `after`, IDs de historial: cadenas decimales u64 para conservar precisión. Toda petición incluye `protocol:1`, `request_id`, `session` (`null` al conectar) y `body`. La respuesta correlaciona el ID, incluye sesión y revisión y discrimina `ok` con `result` o `error {code,message}`. Permisos y contexto los determina el host, nunca la petición. Un error de transporte puede ocurrir después de confirmar: no reintentar automáticamente, reconectar y consultar. No se garantiza deduplicación global de request IDs.

```json
{"protocol":1,"request_id":"00000000000000000000000000000001","session":null,"body":{"op":"hello"}}
```

Operaciones: `hello`, `query` (summary, layers, entities, inspector, history, geometry), `events` (after), `dispatch` (project, expected_revision, command). `query` es una proyección de una revisión comprometida; las páginas de layers/entities (máximo 256) se ordenan por ID, con `parent` y `sibling_index` para reconstruir el orden real. No confundir flags locales de bloqueo/visibilidad con efectivos. Para combinar páginas, todas deben tener igual revisión; si cambió, reiniciar la lectura. No se evalúan símbolos ni propiedades animadas. Los eventos se consultan desde la última revisión vista; se guardan los últimos 128 cambios, y un hueco devuelve `resync` (reconsultar). No se emiten eventos por no-op, error o validación. Los previews del dispatcher aún no se exponen por wire.

Diez IDs de v0.0.15 disponibles en el DTO: DOC-008/009, EDT-001/002/010, TRF-001, APP-001/002/005/006. La operación `Batch` queda en API Rust; VEC-003 incorpora inserción estructural de rectángulos raíz; no hay selección real. `DOC-008` recibe dimensiones, fps_n/fps_d y frames; el motor calcula duración. Los tipos TS se extraen mecánicamente de la declaración `TYPESCRIPT_SCHEMA` en `wire.rs`; esa declaración se mantiene manualmente junto a serde (no es reflexión automática). El cliente valida el envelope, correlación, tipo de respuesta y revisión; validación profunda de cada DTO pendiente. `EngineBridge.dispatch` exige pasar la revisión de la proyección utilizada, no la última revisión observada automáticamente.

## Comprobación local

```cmd
python scripts/verificar.py --core
```

Incluye cinco tests Rust de sesión/proyecciones sin dependencias externas. Para construir el host experimental (Cargo puede resolver dependencias externas del workspace):

```cmd
cargo build -p flush-engine --features wire --example bridge_host
```

```cmd
node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe
```

El smoke test utiliza exclusivamente la fixture, prueba consultas, movimiento, undo/redo, errores y eventos. Para conectar el editor, detener el servidor anterior y ejecutar:

```cmd
npm run dev -- --engine target/debug/examples/bridge_host.exe
```

Abrir `http://127.0.0.1:5173/?engine=1`. La barra de estado indica si se pudo leer la revisión de la fixture Rust. El servidor lanza el ejecutable con `--read-only`, acepta solo POST del mismo origen/host local con JSON y limita tamaños/tiempos; también restringe operaciones a hello/query/events. No hay IPC productivo ni sincronización de paneles de muestra. La geometría raíz de la fixture se presenta en el lienzo. No exponer el servidor de desarrollo a redes externas. Sin flag, `npm run dev` conserva arranque offline.

## VEC-003 — rectángulo experimental

El catálogo A00 mantiene su contrato propuesto; este DTO de transporte es un subconjunto explícito (sin el contexto completo ni otras primitivas): `id: "VEC-003", composition, layer, origin: {x,y}, width, height, radii: [TL,TR,BR,BL], appearance`. El host deriva `Context::Object`; el dispatcher valida revisión, permisos, capa raíz y parámetros. Los comandos generales de eliminación y edición de primitivas están pendientes. `geometry` recibe `composition` y retorna `rows` con `id`, `path`, `matrix` en orden SVG a,b,c,d,tx,ty y `appearance`. Proyecta rectángulos raíz visibles en orden de capas; límite de 2048. No evalúa jerarquía profunda ni blending. 

El servidor permite solo `VEC-003`, `EDT-001`, `EDT-002`, `TRF-001` además de lectura cuando se activa `--engine-write`. Para probar la herramienta, arrancar `npm run dev -- --engine target/debug/examples/bridge_host.exe --engine-write` y abrir `http://127.0.0.1:5173/?engine=write`. Se usa una fixture efímera única. El smoke nativo ahora también verifica creación y replay exacto de la geometría. No reintentar comandos perdidos: recargar para resincronizar. No confundir la proyección SVG con flush-render de producción.

## v0.0.18 — selección local y traslado confirmado

`geometry.rows` añade `name`, `layer`, `locked`, `width`, `height`, `radii` efectivos (TL, TR, BR, BL) y `position` local. La proyección sigue limitada a rectángulos raíz; no se evalúa la jerarquía profunda. Recompilar host de esta versión: las filas antiguas sin estos campos son rechazadas por el cliente. Selección local de sesión (sin mutación del documento ni entrada de historial); SEL-001/002/003/004 se comportan como intenciones UI, no como handlers Rust/wire. TRF-001 se envía con `targets: [{root,entity,instance_path: []}]`, `delta: {x,y}`, `space: "scene"` y revisión esperada. La selección se depura tras consultas confirmadas. P01/P03/P24 reflejan proyección e historial; edición directa y reparenting pendientes. `--engine-write` es imprescindible para traslados. Prueba nativa ampliada con traslado múltiple y undo/redo exactos, pendiente de ejecución.


## Persistencia v0.0.19 (host experimental)

`hello` puede incluir `persistent: true` cuando el host recibe `--project` o `--new-project`. La operación `{op:"save",expected_revision:"N"}` requiere sesión válida, lectura y escritura, revisión actual y un archivo configurado por el host. No recibe rutas desde el cliente. Respuesta `{kind:"saved",revision:"N"}` solo tras confirmar guardado; no incrementa revisión ni crea historial. Error `persistence_error` o `stale_revision`; después de timeout comprobar el archivo y reconectar, no reintentar a ciegas. La reapertura crea otra sesión y reinicia revisión/historial. DOC-002/DOC-004 están cubiertos parcialmente por el host, no son handlers completos del dispatcher.

## v0.0.21 — Transformaciones afines

TRF-002 recibe `targets, angle, pivot, space`; TRF-003 `targets, factors, pivot, space`; TRF-004 `targets, angles, pivot, space`; TRF-005 `targets, pivot, space, preserveAppearance`. Ángulos en radianes, factores con signo; pivot y delta expresados en el espacio declarado. Para Scene: `L' = P⁻¹ · T(q) · A · T(-q) · P · L`; Parent: premultiplicación de L; Local: postmultiplicación de L. En TRF-005 únicamente scene/local: convertir punto de escena con inversa global y compensar posición si preserveAppearance. Se rechazan resultados singulares/mal condicionados en las tres operaciones lineales y locks heredados/descendientes bloqueados. Se omiten descendientes ya cubiertos por ancestro seleccionado para evitar doble transformación lineal. El parche guarda el Transform completo antes/después; un comando para toda la selección. GeometryRow añade pivot local; matrix sigue global. Recompilar host y regenerar contratos conjuntamente; el protocolo sigue siendo experimental 1. El puente HTTP optativo de escritura admite los cuatro IDs explícitos. UI: operaciones en espacio de escena, T07 para una hoja, Shift proporción/15°. Las pruebas Rust y de integración wire permanecen pendientes.

## v0.0.22 — API temporal experimental

TIM-013: `action` create con entity/channel o remove con track. ANI-001: composition, track, time, value. ANI-002: composition, track, key. ANI-003: los mismos y time absoluto (colisión rechazada). ANI-004: value. ANI-007: interpolation (Linear/Step). Subconjunto de DTO propio del laboratorio, no contrato A00 final; un track existente y una clave por comando. El contexto trusted host es Timeline, y el transporte HTTP exige modo escritura.

Time: `{numerator:number,denominator:number}` reducido, no negativo, ambos <= 10^12. Los IDs permanecen hex de 128 bits. El intervalo de escena es [0,duración). `tracks` consulta por composición con offset/limit (1–2 tracks por página); `geometry_at` requiere composition/time y devuelve `kind:geometry` con la revisión sin modificar. `geometry` sigue proyectando constantes de edición; no sustituir la proyección de edición por la evaluada hasta diseñar auto-key y playback. Antes y después de claves se conserva el valor extremo; un track vacío usa la constante.

Validación nativa: `node scripts/test-animation-native.mjs target/debug/examples/bridge_host.exe` tras compilar el host. P10/P12 no conectados aún.

## v0.0.23 — EXP-002 (trabajo externo, experimental)

La UI usa `tracks` y `geometry_at` para seek/play y los comandos TIM/ANI previos para editar claves. La vista temporal es de solo lectura geométrica y no altera la revisión. Exportación local, no admitida por HTTP: `cargo run -p flush-engine --features wire --example export_png -- prueba.flush salida_png 0 24`. Se toma la primera composición guardada, no el estado sin guardar de la interfaz; la carpeta debe no existir. Admisión de rango en `flush-commands/src/exp.rs`, renderer de secuencia en `flush-export`. No añade historial. Ver aceptación V03 y límites de README. Compilación nativa pendiente.

## VEC-001 — Pluma inicial (v0.0.27)

DTO experimental: `id: "VEC-001", composition, layer, anchors: [{position, incoming, outgoing}], closed, appearance`. Controles absolutos en coordenadas de escena; el motor normaliza respecto a la primera ancla. Una entidad raíz y un contorno por comando. Context::Object, permisos, revisión, capa y límites comprobados; IDs asignados solo por Rust. Abierto requiere trazo y no relleno. Cerrado exige tres anclas. `geometry` incorpora `kind`, `bounds_origin`, `fill_rule`. El exportador de rectángulos no acepta paths. Schema 3 para persistencia, lectura anterior 1/2. Validación Rust y smoke nativo pendientes.

### v0.0.28 — Direct selection (experimental)

`VEC-004 {composition,entity,segment,t}` divide a t interior; `VEC-006 {composition,entity,vertex,position}` mueve un ancla; `VEC-007 {composition,entity,vertex,outgoing,position,smooth}` mueve el control incidente y opcionalmente refleja el opuesto. IDs hex tipados, posición local, contexto Object, revisión esperada y permisos de escritura. GeometryRow.topology expone los contornos authored. El payload no sustituye el contrato propuesto SubelementAddress. Sin nueva versión de archivo.

## v0.0.29 — VEC-003 y VEC-017
VEC-003 conserva el DTO previo; `shape` opcional es `{kind:"ellipse"}`, `{kind:"arc",start,sweep}` o `{kind:"polygon",sides,inner_ratio,corner_radius}`. `radii` debe ser [0,0,0,0] para estas variantes. Arcos sin fill. VEC-017 experimental: `{id:"VEC-017",composition,entity}` convierte una nueva primitiva, preservando el cache cúbico y sus IDs. Ambos requieren escritura, revisión y contexto objeto. Rectángulos previos no se convierten todavía. P01 muestra parámetros y T02+Enter convierte.
