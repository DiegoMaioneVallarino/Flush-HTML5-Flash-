# SVG subset experimental — v0.0.46 (V04)

## Contrato

`flush_io::svg::import_svg(&str, first_id) -> Result<(VectorArtwork, u128), InterchangeError>` analiza un documento aislado; el llamador reserva un rango de IDs fresco, y solo confirma el siguiente ID tras una futura inserción documental exitosa. `flush_export::svg::export_svg(&VectorArtwork) -> Result<SvgExport, InterchangeError>` devuelve XML y una lista de pérdidas RGB por índice de objeto y propiedad. `VectorArtwork` (flush-geometry::interchange) es una representación de transferencia, no un documento .flush, una composición animada ni un snapshot de entidades. No incluye estilos que no pueda representar. El futuro adaptador de documento debe comprobar todos los efectos, perfiles, recursos, capas, etc. antes de construirla. No se descartan atributos desconocidos ni objetos incompatibles de un SVG de entrada: se rechaza la operación completa. No se ejecuta XML, ni se cargan recursos externos.

## Subconjunto inicial

- Raíz `svg`, namespace `http://www.w3.org/2000/svg`, `width`/`height` numéricos positivos, `viewBox` opcional exactamente `0 0 width height`. Sin unidades CSS ni escala de viewport. ASCII; declaración XML opcional exactamente `<?xml version="1.0" encoding="UTF-8"?>`. Solo elementos planos directamente bajo la raíz, autocerrados o con cierre explícito vacío. Sin comentarios, DTD, entidades, namespaces adicionales, texto, CDATA o instrucciones de procesamiento adicionales.
- `path`: M L H V C Q Z (mayúsculas y minúsculas), coordenadas relativas/absolutas, repeticiones implícitas de parámetros; tras Z se requiere un nuevo M para continuar. Subpaths de al menos dos anclas; ciclos de una sola ancla no admitidos. Líneas y cuadráticas elevadas a cúbicas mediante las funciones existentes. El cierre explícito que termina exactamente en el punto inicial reutiliza ese vértice. No soporta A, S, T. Las coordenadas se representan en f64, no aritmética exacta simbólica.
- `rect` sin radios, `line`, `polygon`, `polyline`: se normalizan a paths (no se conserva el tipo primitivo; el relleno de `line` es visualmente irrelevante y se normaliza a none). El orden de los elementos se conserva. Los paths abiertos conservan su regla de relleno SVG, que cierra implícitamente el área para pintar; no se cambia su topología abierta.
- `fill`, `stroke`: `none`, `black`, `white`, `#RGB`, `#RRGGBB`. Default SVG negro de relleno y sin trazo. Opacidad de cada pintura y del objeto, `stroke-width`, `stroke-linecap` (butt/round/square), `stroke-linejoin` (miter/round/bevel), `stroke-miterlimit` exclusivamente 4, `fill-rule` (nonzero/evenodd). Única transformación admitida: `matrix(a b c d e f)` no singular, se conserva separada de geometría. No se admite CSS, grupos, IDs de origen, máscaras, filtros, gradientes, ancho variable, imágenes, texto, metadatos, animación, links o scripts.
- Exportación siempre a `path` con M/C/Z, propiedades explícitas y matriz. IDs de edición internos no son IDs SVG y se regeneran al importar. Se conserva alfa en f64 y se informa por propiedad si un canal RGB debe redondearse a 8 bits sRGB. No se hornean efectos ni se silencian gradientes incompatibles. El consumidor puede rechazar pérdidas. El ejemplo CLI rechaza toda pérdida reportada y no sobrescribe destinos existentes.
- Límites: 4 MiB de entrada/salida, 1024 objetos, 16384 segmentos cúbicos agregados, 1024 contornos por path, coordenadas/valores espaciales absolutos hasta 1e9, 24 atributos por elemento, presupuesto de tokens. No se garantiza compatibilidad con XML/SVG general, ni rendimiento de producción; se exige ampliar el subset y fixtures externos en V16.

## Reproducción

```cmd
cd /d C:\Users\diext\loosh-animator && python scripts/verificar.py --core
```

La suite Rust de roundtrip usa los módulos de código reales mediante `#[path]` (sin dependencias de registro en el modo directo); Cargo compila los crates registrados. Diez pruebas cubren preservación de controles, cierres, huecos, reglas de relleno, estilo, transformaciones, límites y rechazos. La fixture `fixtures/svg/v04-subset.svg` se copia al workspace nativo aislado. Tres pruebas Node son estructurales, no ejecución del códec.

```cmd
cargo run -p flush-export --example svg_roundtrip -- fixtures/svg/v04-subset.svg prueba-v046.svg
```

Requiere Cargo y dependencias disponibles. Usa un nombre nuevo para el destino; no lo reemplaza. No es un comando de importación/exportación desde el editor, ni acepta `.flush`.

## Pendiente

No se ejecutó Rust/Cargo en este entorno. No se certifica roundtrip, parser de producción, compatibilidad con Illustrator/Flash o renderizado en navegador. Quedan pendientes el puente transaccional de importación, EXP-004, diálogo de pérdidas, gradientes/máscaras compatibles, arcos, grupos, XML general, fuentes, preservación de semántica documental, pruebas de interoperabilidad externas y renderizado vectorial. No hay cambios de esquema ni de diseño de interfaz.
