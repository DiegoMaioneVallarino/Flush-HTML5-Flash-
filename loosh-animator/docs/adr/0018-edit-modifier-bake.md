# ADR-0018 · Edit / Modifier / Bake

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Graphics engineer. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0002,0010.

## Contexto y fuente
Baseline 2.0 §§07–08; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Solo edición destructiva; todo procedural; fuente y resultados derivados separados.

## Decisión propuesta y justificación
Edit modifica fuente con patch; Modifier preserva fuente y stack ordenado; Bake convierte evaluación en recurso persistente explícitamente, con undo y remapeo. Triangulación/cache no es fuente.

## Consecuencias y costes
Permite reversibilidad y reutilización; requiere política de identidad y dependencias.

## Evidencia exigida / puerta
Booleanas con hueco; modifier bypass; bake y undo restauran fuente, stack y selección.

Puerta: V04/V09. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Conservar recurso fuente y respaldo durante migración; no hornear silenciosamente.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
