# ADR-0010 · Topología vectorial
**Estado: propuesta; spike pendiente A01–V04.** Dependencias: 0003, 0009, 0018.

## Decisión propuesta
Separar paths authored (Bézier cúbicas, f64, IDs estables, contornos y perfiles de grosor), regiones topológicas derivadas y malla de render descartable. Primitivas conservan parámetros hasta conversión explícita. Evaluar mapa planar/half-edge para intersecciones, merge drawing y cierre de huecos; no comprometerlo sin pruebas de robustez. Objetos independientes, edición de regiones y subcapas artísticas son comportamientos diferentes sobre contratos compatibles. Predicados robustos y tolerancias dependientes de unidades, sin redondeo indiscriminado. La teselación no cambia los datos authored.

## Evidencia y reversión
El RenderPlan A01 solo admite rectángulos opacos alineados a píxel; no prueba topología, antialiasing o curvas. Spike V04: intersecciones, tangencias, huecos, contornos degenerados, orden y remapeo de IDs, fuzz y estabilidad en escalas extremas. La implementación topológica podrá sustituirse preservando paths authored. Aprobación pendiente.

## Evidencia incremental · v0.0.25

Se escribe el modelo authored en `flush-geometry/src/paths.rs`: un GeometryId por path, VertexId y SegmentId únicos dentro del path, contornos ordenados, controles cúbicos absolutos locales, winding NonZero/EvenOdd almacenado. Límites provisionales: 1024 contornos, 16384 segmentos, coordenadas finitas en ±10^9 unidades. Contorno con mínimo dos anclas; se admiten cruces y coincidencias geométricas como fuente (no se certifica su región). División con Casteljau: el ID anterior queda en la primera mitad y se devuelve remapeo de parámetro; nuevos IDs proporcionados por el llamador, que deberá garantizar no reutilización histórica. La inversión preserva IDs y transforma t a 1−t; mover ancla desplaza sus controles incidentes. Ediciones que pueden invalidar la cadena validan una copia temporal antes de sustituirla. El índice de contorno es local a una revisión, no una identidad persistente.

No se ha elegido DCEL frente a arreglos locales ni validado booleanas, rellenos, robustez de intersecciones o teselación. No se modifica el documento, la serialización, el renderer ni el catálogo de handlers. Diez pruebas Rust escritas, compilación pendiente. Esta implementación es una propuesta de base compatible con ambas alternativas, no aprobación del ADR.

## Evidencia incremental · v0.0.26

`paths.rs` añade CubicBezier puro y resolución por SegmentId, derivadas y tangente opcional, límites analíticos (f64) y aplanado adaptativo con parámetros. La cuerda elevada a cúbica permite acotar la desviación paramétrica por la diferencia de controles en aritmética real, incluyendo retroceso colineal. Se reserva margen numérico provisional y se rechazan tolerancia/recursos insuficientes (65 536 aristas, profundidad 32). La tolerancia es local, no de pantalla; falta la conversión dependiente del viewport y validación de robustez. No se certifica una cota de intervalos, intersecciones ni regiones. Doce pruebas Rust escritas, no ejecutadas; dos nuevas comprobaciones estáticas Node pasan. Sin cambios de decisión, se mantiene propuesta y aprobación pendiente.

### Revisión experimental v0.0.29
ParametricShape conserva dimensiones y parámetros con un cache cúbico validado. Arcos y elipses aproximados; fillets cuadráticos para polígonos. VEC-017 elimina explícitamente metadatos preservando path e IDs; undo los restaura. T02 no edita primitives sin conversión.
