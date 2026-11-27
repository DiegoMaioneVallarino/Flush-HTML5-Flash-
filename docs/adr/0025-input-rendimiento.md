# ADR-0025 · Input y rendimiento
**Estado: propuesta; A01 pendiente de medición.** Dependencias: 0001, 0012, 0016. Responsable interaction/graphics/QA.

## Decisión propuesta
Separar presupuesto de reproducción (objetivo 60 Hz, 16.67 ms por fotograma presentado) de latencia de dibujo entrada→píxel (objetivo inicial p95 <= 33 ms a 60 Hz en carga moderada, hipótesis a validar). No confundir timestamps de callbacks ni envío GPU con presentación. Capturar eventos coalescidos, presión e inclinación si soportados, preview no destructivo y commit único. Probar dispositivos reales; usar captura de alta velocidad o instrumentación calibrada para latencia física. Registrar p50/p95/p99, entorno y carga, y condiciones de energía. A 120 Hz redefinir objetivos según hardware, no prometer cumplimiento.

## Evidencia y reversión
Protocolo en `benchmarks/lab/protocolo.md`. El renderer CPU headless no mide presentación ni pincel. `resultados.csv` permanece sin resultados. Gate: comparar los cuatro hosts, revisar degradación/fallback y fijar objetivos por dispositivo; ajustar presupuesto con evidencia, no modificar el catálogo de funciones.
