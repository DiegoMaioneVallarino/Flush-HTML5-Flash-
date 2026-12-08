# ADR-0009 · Capas y exposiciones

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Lead / animation. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0002,0008.

## Contexto y fuente
Baseline 2.0 §03; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Capa contiene todo; columnas como segundo documento; entidades, elementos y tracks separados.

## Decisión propuesta y justificación
Layer organiza composición; Entity pertenece a capa y padre espacial separado; Element agrupa Drawing; ExposureTrack de entidad restringido a su Element; Exposure [inicio,fin) DrawingId o vacío. X-Sheet/Timeline son proyecciones. Editar dibujo compartido propaga; duplicar crea ID.

## Consecuencias y costes
No duplicar modelos temporales. Cambiar capa explícitamente; rechazar referencias colgantes y solapamientos.

## Evidencia exigida / puerta
Dos entidades en capa, boca 5 dibujos y cejas independientes; holds/vacíos; reabrir sin duplicar recursos.

Puerta: V01/V02/V05. Evidencia actual: redacción y revisión estática del contrato; v0.0.49 añade un modelo aislado `flush-animation/src/exposure.rs` y ocho pruebas Rust escritas sin ejecutar. Intervalos semiabiertos, blank/gap diferenciados, FPS racional y búsqueda sin estado. El catálogo de pertenencia e IDs procede del llamador; persistencia, documento, comandos y proyecciones pendientes. v0.0.50 añade `flush-document/src/drawings.rs`: Element con DrawingScope real en memoria, ArtLayers y referencias externas validadas, duplicación mediante mapa explícito de geometrías, protección de borrado ante los tracks suministrados. Ocho pruebas Rust escritas sin ejecutar. Sin ProjectSnapshot, IDs globales ni comandos. No hay prueba nativa ejecutada ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migrar relaciones y preservar exposición/orden; validar equivalencia visual.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
