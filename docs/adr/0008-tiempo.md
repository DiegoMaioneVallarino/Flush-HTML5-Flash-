# ADR-0008 · Tiempo y remapeo

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Animation engineer. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0006,0009,0017.

## Contexto y fuente
Baseline 2.0 §06; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Frame entero; segundos float; racional exacto.

## Decisión propuesta y justificación
Racional reducido con denominador positivo, operaciones checked. FPS racional; UI 1-based/motor 0-based. Keyframes subframe; exposiciones en límites de frame [inicio,fin). t_local=(t_parent-start)*rate+offset. Loop usa módulo euclídeo para duración positiva; once clamp; fixed usa valor explícito. Retime preserva segundos o frames por elección. Playback usa reloj monotónico, audio maestro cuando aplica; simulación paso fijo.

## Consecuencias y costes
Seek reproducible; overflow y duración inválida deben rechazarse. Tiempos racionales no se acumulan por refresco.

## Evidencia exigida / puerta
24fps→30fps, rate=1/2, seek subframe; loop negativo, hold/vacío; comparar export.

Puerta: V03/V05/V06. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migrar con conversiones exactas y reportar pérdidas si representación cambia.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.
