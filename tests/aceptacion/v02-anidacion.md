# V02 — Anidación: primer subconjunto (v0.0.20)
Estado: código preparado, aceptación pendiente de compilación y prueba nativa.

1. Compilar y ejecutar `python scripts/verificar.py --core`. La integración `anidacion.rs` comprueba agrupación, IDs, orden, matrices afines reflejadas y sesgadas, undo/redo, desagrupación, ciclo, bloqueo, singularidad y proyección heredada.
2. Compilar `cargo build -p flush-engine --features wire --example bridge_host` y arrancar el modo de escritura con un archivo de prueba. Abrir `?engine=write`. Crear dos rectángulos contiguos en la capa raíz. Abrir P03; seleccionar ambos con Ctrl+clic y pulsar Agrupar. Esperar revisión confirmada.
3. Resultado: aparece un grupo con ID nuevo; la geometría global conserva orden y matrices. Doble clic en el grupo para entrar; seleccionar una hoja en P03 o lienzo, moverla, comprobar P01 (posición local) y P24. Salir con el botón ↑. T14 solo está habilitada en raíz.
4. Crear un segundo grupo de dos rectángulos. Entrar en el primero, seleccionar una hoja y elegir el segundo como nuevo padre. Cambiar padre: coordenadas globales sin salto, ID intacto, nuevo orden al final del destino. Probar raíz como padre nulo. Probar desagrupar y Ctrl+Z/Y; deben restaurar relaciones y valores exactos, con contador de ID monotónico.
5. Rechazar agrupación no contigua, mezcla de capas, padres que no son grupos, ciclos, bloqueos, transformaciones singulares y revisiones obsoletas sin mutar documento. Guardar con Ctrl+S y reabrir por host; comparar estructura y matrices. Repetir con `node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe` y pruebas de persistencia.

No se certifica V02 todavía: capas editables, selección del grupo desde canvas, creación dentro de grupo, drag/drop nativo, T02 de subelementos, pivotes, escala, rotación, snapping, alineación y aceptación visual pendientes. El grupo inicial es neutro; desagrupar grupos con apariencia/recursos/extensiones no está soportado. Reparenting únicamente en la misma capa, una entidad, siempre preservando mundo; puede cambiar su orden de dibujo. Los grupos se seleccionan desde P03, no se arrastran desde el canvas.

### v0.0.21 — criterios adicionales de transformación (pendientes de aceptación nativa)
- En modo escritura, dibujar dos rectángulos, seleccionar con V; activar T03/T04/T05/T06/T07. Arrastrar esquinas, punto de rotación, laterales de sesgo y pivote (solo un rectángulo). Cada gesto se confirma una vez al soltar; Escape cancela; Shift mantiene escala uniforme o ajusta ángulo a 15°. Probar reflexión cruzando el anclaje. No usar documentos importantes.
- Probar selección múltiple, undo/redo exacto y continuidad geométrica dentro de un grupo transformado. Cambiar pivote sin mover el dibujo, y comprobar que la rotación posterior usa ese punto.
- `python scripts/verificar.py --core`: cuatro nuevos casos de anidacion.rs verifican matrices, pivot, historial, bloqueo, singularidad y ancestro/descendiente. `node scripts/test-bridge-native.mjs target/debug/examples/bridge_host.exe`: smoke de TRF-002 a 005 tras recompilar.
- Pendiente prueba manual de gestos, snapping de objetos, P01 editable, opciones avanzadas de P02 y cierre V02.
