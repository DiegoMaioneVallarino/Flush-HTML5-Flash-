# V01 · Flujo de aceptación: crear, mover y recuperar un rectángulo

Estado: plan de prueba, no ejecución. Depende de A00/A01 aprobados. Fuente: inventario V01 y especificación §§09,31,34. Fixture sintética propuesta, no proyecto `.flush` existente. Los resultados de la UI mock no satisfacen este flujo.

## Preparación
- Abrir editor de producción seleccionado por ADR-0001. Proyecto “Rectángulo”, composición 1920×1080, 24/1 FPS, 120 frames, una capa dibujo desbloqueada. Fondo y política de color según ADR-0014.
- Zoom 100% = escala lógica 1:1; anclar vista y registrar DPR. No confundir con el encuadre 100% del mockup. Posición y tamaños en coordenadas de escena.
- Capturar revisión inicial r0, snapshot documental normalizado, historial vacío. Verificar P01, P02, P06, P24 y P26 accesibles.

| Paso | Acción / contrato | Resultado esperado |
|---|---|---|
| 1 | DOC-001, diálogo y P06 | Composición válida, identificadores persistentes, capa editable |
| 2 | T14, VEC-003 arrastrar de (100,100) a (300,220) | Preview; al soltar: rectángulo 200×120, origen 100,100; una edición confirmada |
| 3 | T01, SEL-001 / SEL-002 | Selección correcta, sin modificar revisión ni documento; P01 coincide con motor |
| 4 | TRF-001 arrastrar +40,+20 | X=140,Y=120; una transacción aunque existan 20 muestras del puntero |
| 5 | TRF-001 preview +20, Escape | X=140,Y=120; revisión, historial y hash authored intactos |
| 6 | EDT-001 / EDT-002 | Undo X=100,Y=100; redo X=140,Y=120; mismo ID, tamaño, orden; revisiones monotónicas |
| 7 | APP-001 / APP-002 | Cambiar relleno/trazo; validar valores y reflejar P01/viewport/P24 |
| 8 | CAM-005/006/007 | Pan, zoom y rotar vista; snapshot de documento idéntico |
| 9 | DOC-004 / DOC-005 | Guardado atómico de snapshot; marcador limpio solo si coincide con revisión escrita |
| 10 | DOC-003 y DOC-002 | Reabrir: mismos IDs, valores, geometría, referencias y orden; render comparable con tolerancia A01 |
| 11 | DOC-006 | Simular interrupción de guardado, recuperar copia separada sin sobrescribir original |

## Casos negativos obligatorios
- Payload con NaN, ancho negativo, ID desconocido, revisión obsoleta o formato incompatible: error tipado; no mutación parcial.
- Selección fuera de contexto o entidad bloqueada: rechazar edición, no crear historial. Preparar fixture bloqueada mediante datos de prueba si el comando HIE-006 aún no está disponible.
- Con zoom 200%, desplazamiento 40 CSS px equivale a 20 unidades cuando vista no rota y DPR se convierte correctamente. Con rotación verificar la matriz inversa.
- Cancelar cierre de documento modificado conserva pestaña y contenido. Cancelar diálogo no crea documento.
- Dos resultados fuera de orden: confirmar X=140, luego X=160; resultado viejo no sobrescribe el nuevo.
- Simular fallo de IO antes del reemplazo atómico: archivo anterior permanece válido.

## Evidencia requerida (futura)
`tests/aceptacion/v01-objeto.md`, `engine/crates/flush-engine/tests/objeto.rs`, `engine/crates/flush-commands/tests/undo.rs`, `engine/crates/flush-io/tests/round_trip.rs`. Adjuntar hash/revisión, log de comandos, resultado de pruebas y captura/render de referencia, no solo captura de UI. P26 debe identificar backend real y métricas disponibles; no pasar datos ficticios como medidos. PO acepta flujo, QA prueba, lead revisa invariantes. Ninguna prueba de este flujo se declara pasada en A00.
