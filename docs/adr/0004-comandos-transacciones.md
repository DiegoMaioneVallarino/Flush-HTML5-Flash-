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
