# ADR-0015 · Texto y fuentes
**Estado: propuesta; requiere aprobación antes de V04.**

Separar texto authored, shaping y glyph runs derivados. Evaluar HarfBuzz/rustybuzz y el motor de fuentes del sistema, comparando RTL/bidi, ligaduras, escrituras complejas, sustitución y fallback, licencias de embedding y reproducibilidad. No convertir texto a paths de forma automática; la conversión debe ser explícita. No empaquetar fuentes sin licencia. La rasterización V03 no soporta texto.

## Evidencia y reversión
Ningún candidato se ha medido. Pruebas V04: árabe con bidi, ligaduras latinas, combinantes, emoji, fallback y fuentes faltantes, caret/selección y round-trip. Mantener el contenido fuente independiente del shaper para sustituirlo. Decisión definitiva pendiente.
