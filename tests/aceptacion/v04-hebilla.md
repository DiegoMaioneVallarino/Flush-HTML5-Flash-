# V04 — Hebilla con hueco

**Estado: preparada, no aceptada.** La cobertura de rutas no cierra la puerta funcional V04. Este flujo comprueba una sección vertical del motor, no la totalidad del editor.

## Entrada reproducible

Proyecto temporal de 64 × 64, 24 fps, 24 fotogramas. Contorno exterior rectangular de (8,8) a (56,56); recorte interior de (24,24) a (40,40). Ambos son paths cerrados de segmentos cúbicos lineales. Diferencia A−B, área esperada 2048 unidades². Una vez materializada explícitamente, la hebilla tiene dos contornos orientados (NonZero), relleno sólido dorado y ningún trazo. Cambiar a azul RGBA (0,0.5,1,1).

## Prueba automatizada prevista

1. Reservar IDs mediante el asignador del documento; calcular `boolean_paths` (Difference) sin alterar los operandos.
2. Comprobar área, dos anillos, un hueco y materialización con IDs frescos. Crear la entidad de prueba con `Project::create_entity`; esta inserción de fixture **no** es VEC-012 transaccional.
3. Usar APP-001 para recolorear, deshacer y rehacer; comprobar igualdad del documento antes/después y conservación de la topología. Proyectar la entidad con `Query::Geometry`.
4. Guardar `hebilla.flush` en directorio temporal y reabrir; verificar igualdad completa y huella. Rasterizar proyección reabierta: (12,12) = RGBA8 (0,128,255,255), (32,32) y (2,2) = transparentes.
5. Exportar fotograma 0 con el host EXP-002, verificar firma PNG, dimensiones 64 × 64, marcador COMPLETE e integridad de archivo de entrada. El test comprueba píxeles en el buffer RGBA, no decodifica el PNG. Los temporales se eliminan.

```cmd
python scripts/verificar.py --core
cargo test -p flush-engine --features wire --test hebilla
cargo test -p flush-assets
```

El validador aislado `python scripts/validate-native.py` incluye el test con wire en su suite de workspace; nunca usa archivos del usuario. Guardar el reporte y logs como evidencia antes de marcar resultados. En la entrega v0.0.48 no hay rustc/Cargo disponible: ambos tests de hebilla y las cuatro pruebas de paleta están escritos, no ejecutados.

## Aceptación manual completa (pendiente)

- Crear dos figuras cerradas desde la UI, seleccionar, ejecutar VEC-012 Difference, comprobar recorte editable y deshacer/rehacer de la propia operación. Actualmente no hay handler de VEC-012 ni UI booleana.
- Rellenar una región con T19; verificar que líneas originales y hueco se conservan. Modificar el color con paleta vinculada y comprobar propagación a varios objetos; integración APP-007/008/009/015 y persistencia de links todavía pendientes.
- Dibujar con T09/T10/T11, cortar/borrar, editar ancho, gradientes y propiedades; validar limitaciones de la topología, texto real, art layers, intercambio SVG y PNG, incluido resultado visual en navegador y exportación.
- Guardar, cerrar, reabrir y comprobar identidad, apariencia y geometría. Probar errores y undo/redo, comprobar no pérdida de datos. Registrar versión, entorno, resultados y capturas. No aprobar hasta superar las pruebas y cubrir el alcance del inventario y especificación.
