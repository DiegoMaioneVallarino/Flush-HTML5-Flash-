# ADR-0011 · Dominios y foco

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: UI engineer / lead. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0006,0012.

## Contexto y fuente
Baseline 2.0 §05; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Array único de IDs; selecciones por dominio con foco activo.

## Decisión propuesta y justificación
Dominios Object, Layer, Geometry, Mesh, Raster, Text, Timeline, Keyframe, Graph, Rig, Asset. Contextos escena/grupo/símbolo/geometría/rig/raster/texto. Delete/clipboard/Select All siguen foco; Escape cancela gesto antes de salir; selección bloqueada no autoriza edición. Direcciones de subelemento se remapean o invalidan al cambiar topología.

## Consecuencias y costes
Permite mantener selección de objetos y claves; exige dispatch contextual, IME y pruebas de teclado.

## Evidencia exigida / puerta
Delete en campo de texto no borra objeto; Ctrl/Cmd+A en timeline selecciona celdas; navegación anidada y cancelación.

Puerta: V01–V09. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migrar preferencias de selección; no persistir índices transitorios.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
