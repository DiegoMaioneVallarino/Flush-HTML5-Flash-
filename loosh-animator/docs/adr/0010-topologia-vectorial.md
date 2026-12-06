# ADR-0010 · Topología vectorial
**Estado: propuesta; spike pendiente A01–V04.** Dependencias: 0003, 0009, 0018.

## Decisión propuesta
Separar paths authored (Bézier cúbicas, f64, IDs estables, contornos y perfiles de grosor), regiones topológicas derivadas y malla de render descartable. Primitivas conservan parámetros hasta conversión explícita. Evaluar mapa planar/half-edge para intersecciones, merge drawing y cierre de huecos; no comprometerlo sin pruebas de robustez. Objetos independientes, edición de regiones y subcapas artísticas son comportamientos diferentes sobre contratos compatibles. Predicados robustos y tolerancias dependientes de unidades, sin redondeo indiscriminado. La teselación no cambia los datos authored.

## Evidencia y reversión
El RenderPlan A01 solo admite rectángulos opacos alineados a píxel; no prueba topología, antialiasing o curvas. Spike V04: intersecciones, tangencias, huecos, contornos degenerados, orden y remapeo de IDs, fuzz y estabilidad en escalas extremas. La implementación topológica podrá sustituirse preservando paths authored. Aprobación pendiente.
