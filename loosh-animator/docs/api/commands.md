# Engine Bridge · protocolo experimental 1 (v0.0.16)

Rust mantiene la fuente de verdad. `Session` posee un `Dispatcher`; `&mut self` serializa mutaciones en un único propietario. El transporte productivo está pendiente de ADR-0001. El host de desarrollo usa una fixture desechable (no abre documentos de usuario), una línea JSON por petición y una por respuesta. Sin base64 de imágenes. El servidor HTTP opcional solo expone consultas; la interfaz continúa siendo un mockup.

## Contrato

`request_id` y `session`: hex de 32 caracteres; `project`, `composition`, `entity`: IDs persistentes hex. `revision`, `expected_revision`, `after`, IDs de historial: cadenas decimales u64 para conservar precisión. Toda petición incluye `protocol:1`, `request_id`, `session` (`null` al conectar) y `body`. La respuesta correlaciona el ID, incluye sesión y revisión y discrimina `ok` con `result` o `error {code,message}`. Permisos y contexto los determina el host, nunca la petición. Un error de transporte puede ocurrir después de confirmar: no reintentar automáticamente, reconectar y consultar. No se garantiza deduplicación global de request IDs.

```json
{"protocol":1,"request_id":"00000000000000000000000000000001","session":null,"body":{"op":"hello"}}
```

Operaciones: `hello`, `query` (summary, layers, entities, inspector, history), `events` (after), `dispatch` (project, expected_revision, command). `query` es una proyección de una revisión comprometida; las páginas de layers/entities (máximo 256) se ordenan por ID, con `parent` y `sibling_index` para reconstruir el orden real. No confundir flags locales de bloqueo/visibilidad con efectivos. Para combinar páginas, todas deben tener igual revisión; si cambió, reiniciar la lectura. No se evalúan símbolos ni propiedades animadas. Los eventos se consultan desde la última revisión vista; se guardan los últimos 128 cambios, y un hueco devuelve `resync` (reconsultar). No se emiten eventos por no-op, error o validación. Los previews del dispatcher aún no se exponen por wire.

Diez IDs de v0.0.15 disponibles en el DTO: DOC-008/009, EDT-001/002/010, TRF-001, APP-001/002/005/006. La operación `Batch` queda en API Rust; no hay mutaciones estructurales ni selección real. `DOC-008` recibe dimensiones, fps_n/fps_d y frames; el motor calcula duración. Los tipos TS se extraen mecánicamente de la declaración `TYPESCRIPT_SCHEMA` en `wire.rs`; esa declaración se mantiene manualmente junto a serde (no es reflexión automática). El cliente valida el envelope, correlación, tipo de respuesta y revisión; validación profunda de cada DTO pendiente. `EngineBridge.dispatch` exige pasar la revisión de la proyección utilizada, no la última revisión observada automáticamente.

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

Abrir `http://127.0.0.1:5173/?engine=1`. La barra de estado indica si se pudo leer la revisión de la fixture Rust. El servidor lanza el ejecutable con `--read-only`, acepta solo POST del mismo origen/host local con JSON y limita tamaños/tiempos; también restringe operaciones a hello/query/events. No hay IPC productivo, no se conecta el lienzo ni se sincronizan los paneles de muestra. No exponer el servidor de desarrollo a redes externas. Sin flag, `npm run dev` conserva arranque offline.
