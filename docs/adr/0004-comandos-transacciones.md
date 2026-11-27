# ADR-0004 · Comandos y transacciones

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Lead. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0002,0003.

## Contexto y fuente
Baseline 2.0 §09; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Mutación directa desde UI; snapshots completos; patches tipados con inversa.

## Decisión propuesta y justificación
Actor único por documento. CommandEnvelope incluye id, request_id, expected_revision y payload. Validar antes de mutar. Preview transitorio; commit atómico con forward/inverse, invalidaciones, eventos y revisión. Undo/redo navegan historial sin agregar otra edición; nueva edición elimina redo. Jobs trabajan sobre snapshots y sus commits autorizados se serializan. D/S/V/P/J/A separados.

## Consecuencias y costes
No duplicar estado editable; memoria de historial acotada; conflictos/revisiones obsoletas se rechazan.

## Evidencia exigida / puerta
TRF-001: 20 muestras→1 entrada, Escape→0, undo/redo exacto; error atómico, StaleRevision.

Puerta: V01; undo.rs, objeto.rs. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Versionar patches y journal; migración o lectura de respaldo sin pérdida.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.

## Avance v0.0.15 (no equivale a aprobación)

Se introduce el dispatcher síncrono tipado, parches reversibles de propiedades y ajustes, preview por copia transitoria, rollback de lote y cursor de historial. Se limita a 128 entradas y 1024 parches por transacción. La revisión aumenta por commit y navegación efectiva; un no-op no trunca redo. Las invalidaciones son señales para consumidores futuros; las entidades afectadas directamente se listan y el consumidor deberá invalidar descendientes cuando corresponda. `request_id` es correlación, no deduplicación. Los IDs de historial son revisiones u64 internas, no IDs documentales. La sesión debe evitar reutilizar envelopes entre reaperturas. No existe journal, patch estructural, actor asíncrono ni IPC. `tests/undo.rs` incorpora 12 pruebas pendientes de ejecución nativa, incluida la puerta de 20 previews y una entrada; la aprobación sigue abierta.
