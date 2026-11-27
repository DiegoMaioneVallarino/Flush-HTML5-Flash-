# ADR-0024 · Determinismo y pruebas
**Estado: propuesta; A01 pendiente de aprobación.** Dependencias: 0001, 0008, 0014, 0017. Responsable QA/graphics.

## Decisión propuesta
Fixture versionado, recursos identificados y entradas explícitas: revisión, instante racional, configuración de salida y semilla donde aplique. Pruebas de propiedades para matemática/topología, round-trip, fuzz de entrada, integración y comparación de imágenes. Las referencias no se regeneran durante una prueba. Comparar píxeles decodificados, no bytes comprimidos. Para A01 CPU opaco alineado a píxel: diferencia permitida cero. Para AA, filtros y GPU: tolerancias por efecto y plataforma justificadas por datos, no umbral global arbitrario. Registrar dimensiones, discrepancias y entorno. No confundir deterministic fixture con simulaciones deterministas.

## Evidencia v0.0.12
`tests/referencia/escena-base.png` se genera con Node de forma independiente del Rust, 960×540, 1000 rectángulos, estático, frame 0. `npm run test:render` verifica sus píxeles; `scripts/verificar.py --native` prepara comparación contra Rust para tres cargas/instantes. El PNG de Node no certifica ejecución Rust. Revisión humana del baseline y comparaciones de GPU pendientes. Reversión: conservar referencias anteriores y cambios explícitos en commits.
