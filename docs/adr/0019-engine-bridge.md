# ADR-0019 · Engine bridge
**Estado: propuesta; transporte bloqueado por ADR-0001.** Dependencias: 0002, 0004, 0011. Responsable: engine/interaction.

## Opciones
IPC nativo, llamada WASM, API nativa directa. No duplicar estado documental para compensar diferencias de transporte.

## Decisión propuesta
Un actor Rust por documento. El adaptador expone dispatch, query y subscribe; request_id, documento y expected_revision identifican el trabajo. Resultado de mutación con revisión, invalidaciones, eventos y errores tipados; las proyecciones de lectura tienen revisión y se descartan si son obsoletas. Reconectar mediante snapshot consistente. Los previews no crean revisiones documentales. No transportar imágenes completas por JSON/base64 por frame. La superficie de render depende del backend seleccionado. Los contratos generados desde Rust serán la fuente de verdad, no los tipos provisionales de React.

## Evidencia, límites y reversión
El plan de render actual es independiente de la UI; en A01 todavía no había bridge real. V01 debe probar stale revision, cancelación, sincronización del inspector e historial y errores de transporte. Reemplazar el adaptador sin alterar los contratos de comando. No generar bindings específicos antes de ADR-0001.

## Evidencia incremental v0.0.16

Se añadió `flush-engine` con sesión, consultas y polling de eventos versionados. Wire JSON por stdin/stdout de una fixture local, adaptador TS y prueba HTTP optativa de solo lectura. No selecciona IPC productivo ni cierra ADR-0001. Los permisos se proporcionan por host. No se vinculan las ediciones de la UI al documento, ni se exponen previews por wire. La generación de contratos extrae una declaración TS mantenida junto a los DTO Rust; no hay reflexión automática. Validación nativa pendiente; ver `docs/api/commands.md`.
