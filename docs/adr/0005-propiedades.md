# ADR-0005 · Evaluación de propiedades

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Animation engineer / lead. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0006,0008,0017.

## Contexto y fuente
Baseline 2.0 §§04,06; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Última escritura gana; orden implícito; pipeline tipado y explícito.

## Decisión propuesta y justificación
Authored constante o track→override autorizado→fuentes conectadas/expresiones/controladores en orden explícito→constraints→evaluado. Operadores replace/add/multiply/blend solo si tipo lo permite. PropertySpec tipado incluye rangos, flags, unidades, interpolación, invalidación. Auto-key escribe fuente local; driver conducido no se sobrescribe.

## Consecuencias y costes
Inspector muestra fuente y valor; evita prioridades implícitas; requiere DAG y reglas por tipo.

## Evidencia exigida / puerta
Keyframe 30 + offset 15 con límite 40 produce 40; editar evaluado no cambia authored; fuente incompatible rechazada.

Puerta: V03/V06/V09. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Versionar orden y operadores; migrar/hornear explícitamente si semántica cambia.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.

## Avance v0.0.13
Implementación parcial v0.0.13: 15 esquemas nativos y validación local en `flush-types/src/properties.rs`; no hay evaluación, registro extensible ni contratos UI generados. Pruebas escritas y pendientes de compilación.
