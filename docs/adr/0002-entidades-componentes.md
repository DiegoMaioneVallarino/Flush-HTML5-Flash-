# ADR-0002 · Entidades y componentes

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Lead. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0009,0006.

## Contexto y fuente
Baseline 2.0 §§03–04; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Modelo único por capas; ECS dinámico; componentes nativos tipados + extensiones opacas.

## Decisión propuesta y justificación
Registro híbrido, ID opaco 128 bits, handles densos solo en ejecución. Validar cardinalidad, dependencias y exclusiones. Project/Composition/Layer/Entity distintos. Rust posee el documento; los tipos desconocidos se preservan.

## Consecuencias y costes
Tipado y evolución sin acceso libre a memoria. Requiere validación de referencias y migraciones.

## Evidencia exigida / puerta
Crear dos entidades con componentes distintos; rechazar incompatibilidad; round-trip de componente desconocido.

Puerta: V01; pruebas objeto y round_trip. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migrar schema preservando IDs y blobs opacos; revalidar fixtures.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.

## Avance v0.0.13
Implementación parcial v0.0.13: IDs opacos tipados y handles transitorios en `flush-types/src/ids.rs`. No hay asignador, registro de componentes ni documento. Los tests Rust aún no se han ejecutado.
