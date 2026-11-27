# ADR-0023 · Licencias y contribuciones

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Product / legal / platform. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0001 y distribución.

## Contexto y fuente
Baseline 2.0 §36; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
GPL; permisiva MIT/Apache; MPL-2.0 híbrida; DCO o CLA.

## Decisión propuesta y justificación
Propuesta MPL-2.0 para código propio, DCO para contribución; SDK/ejemplos por decidir. Revisión de contratos de personal, dependencias, codecs, fuentes y atribución. No se publica bajo licencia no aprobada.

## Consecuencias y costes
Compatibilidad de dependencias y derechos de distribución condicionan el stack; revisión jurídica imprescindible.

## Evidencia exigida / puerta
Inventario de terceros/licencias, aprobación humana, SBOM antes de publicar.

Puerta: A00 revisión, V18 release. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Si no compatible, sustituir dependencia o revisar decisión con autorización; no relicenciar terceros.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
