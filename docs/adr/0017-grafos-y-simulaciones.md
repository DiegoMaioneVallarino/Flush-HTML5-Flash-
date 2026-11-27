# ADR-0017 · Grafos y simulaciones

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Animation / graphics. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0005,0008.

## Contexto y fuente
Baseline 2.0 §§06,08; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Ciclos arbitrarios; DAG único; DAG tipado con feedback temporal explícito.

## Decisión propuesta y justificación
Separar grafo espacial, propiedades y procesamiento. DAG por instancia/revisión; tipos compatibles; ciclos algebraicos rechazados. Delay/State explícitos permiten estado previo con inicialización, checkpoint y seek. IK solver acotado con tolerancia y diagnóstico. Export estricta rechaza salida inválida; fallback de preview etiquetado.

## Consecuencias y costes
No simular todos los frames para propiedades puras; simulaciones sí reconstruyen estado. Semillas y cachés versionadas.

## Evidencia exigida / puerta
Ciclo algebraico rechazado; Delay válido; semilla y seek reproducibles; solver sin convergencia reporta fallo.

Puerta: A00 contrato; V09–V11 validación. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Versionar nodos/estado; invalidar caches sin destruir fuente.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
