# ADR-0003 · Coordenadas y unidades

**Estado: Propuesto / pendiente de aprobación.** Fecha de redacción del paquete: 27-11-2026. Responsable por rol: Lead / graphics. Revisor: tech lead + QA; PO/legal cuando corresponda. Dependencias: ADR-0002.

## Contexto y fuente
Baseline 2.0 §05; [especificación](../ENGINEERING_SPEC.md) e [inventario](../PROJECT_STRUCTURE.md). Se necesita estabilizar este contrato antes de su primer uso productivo.

## Opciones consideradas
Y arriba o abajo; matrices fila/columna; f32/f64.

## Decisión propuesta y justificación
Unidades lógicas equivalentes a px a escala 1, origen superior izquierdo, +X derecha/+Y abajo/+Z hacia observador, rotación positiva horaria. f64 authored; f32 relativo al render si procede. Vectores columna, M=T(pos)T(pivot)RKS T(-pivot), Mworld=Mparent Mlocal. Reparent con inversa del nuevo padre; rechazar singularidad. Propuesta K=Ky·Kx, radianes internos y grados UI; si descomposición ambigua preservar matriz afín. Pivote conserva apariencia por defecto.

## Consecuencias y costes
Precisión, zoom y anidación consistentes. Hay que fijar tolerancias y normalización en tests; no convertir matrices singulares a NaN.

## Evidencia exigida / puerta
Local→world→local; 10 grupos; reparent sin salto; zoom 200%; pivote sin cambio visual; matriz singular rechazada.

Puerta: V01/V02; math + anidacion. Evidencia actual: redacción y revisión estática del contrato; sin prueba de motor ni aprobación. Añadir enlaces de pruebas y revisión al cerrar. No confundir esta ADR con una decisión aceptada.

## Reversión y evolución
Migrar matrices/unidades de manera explícita; conservar imagen de referencia.

## Aprobación
Pendiente de responsable y revisión; no hay firmas registradas.

## Avance v0.0.13
Implementación parcial v0.0.13: `flush-math` utiliza [a,b,c,d,tx,ty], K=Ky·Kx, inversión con determinante normalizado <=1e-12 rechazado, bounds f64, vista y DPR. Pruebas de pivote, 10 grupos y reparent escritas pero no ejecutadas. La tolerancia es una propuesta revisable. No equivale a cierre V01/V02.

## Avance v0.0.21
TRF-002/003/004 comparten composición alrededor de un punto, en escena/padre/local; usan descomposición canónica QR con reflexión y reconstrucción verificada (tolerancia relativa 1e-9). TRF-005 preserva apariencia con compensación de posición; se almacena el Transform completo en un parche reversible. En UI se usa espacio de escena, cajas AABB y pivote persistente individual; escala con signo limitada provisionalmente a magnitud [0.01,100] en el gesto, Shift uniforme o rotación por pasos de 15°. Pendientes snapping geométrico, opciones avanzadas, manipuladores de grupos, pruebas nativas y aprobación de ADR.
