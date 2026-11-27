# ADR-0006 · Símbolos e identidad

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Animation engineer / lead. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0002,0008,0009.

## Contexto y fuente
Baseline 2.0 §§03–04,06; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Duplicar geometría; referenciar solo EntityId; rutas de instancia.

## Decisión propuesta y justificación
Symbol referencia Composition reutilizable. EntityAddress=(root,instance_path,entity); PropertyAddress añade componente/propiedad. Override local tipado; Make Unique clona definición con remapeo explícito de IDs; rechazar recursión.

## Consecuencias y costes
Propagación y selección por instancia sin copiar todos los dibujos. Necesita remapeo de selecciones y dependencias.

## Evidencia exigida / puerta
20 instancias, seleccionar dos ojos con rutas diferentes; editar definición y override; Make Unique conserva otras instancias.

Puerta: V06; personaje.rs. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migración de rutas y referencias; no romper overrides existentes.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.

## Avance v0.0.13
Implementación parcial v0.0.13: EntityAddress y PropertyAddress distinguen rutas de instancia; no resuelven referencias ni implementan símbolos/overrides. Tests escritos, pendientes de compilación.
