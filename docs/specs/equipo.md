# FLUSH · Equipo, ownership y aceptación

Estado: roles propuestos, sin contrataciones ni aprobaciones registradas.

Plan orientativo para una persona experimentada a tiempo completo en esfuerzo secuencial, no compromiso. La escala profesional puede excederlo. Contratar por competencias y ownership de contratos, no por número de pantallas.

| Etapa | Rango de referencia |
|---|---|
| Arquitectura y experimentación | 1–2 meses |
| Editor vectorial básico | 3–6 meses |
| Animación y símbolos | 3–6 meses |
| Rigging y deformadores | 4–9 meses |
| Composición y procedimientos | 4–8 meses |
| Runtime y extensiones | 3–6 meses |
| Estabilización y compatibilidad | 3–6 meses |
| Suma secuencial orientativa | 21–43 meses; planificación plurianual y reserva adicional |

| Rol | Ownership / entregables |
|---|---|
| Tech lead / arquitecto Rust | Contratos, ADR, review, integración, riesgos y releases |
| Graphics/geometry engineer | Topología, render, raster, shaders, profiling |
| Animation/rig engineer | Tiempo, exposición, símbolos, solver, deformación |
| UI/interaction engineer | Docks, herramientas, selección, inspector, accesibilidad |
| Runtime/platform engineer | Export, codecs, sandbox, SDK, instaladores y CI |
| QA / performance engineer | Fixtures, automatización, regresiones y matriz de plataformas |
| Product owner / artista técnico | Flujos, criterios, pruebas de producción y alcance |

Equipo pequeño inicial: lead, graphics y UI, con QA/artista parcial; incorporar animación y runtime según gates. Roles pueden combinarse, pero cada módulo tiene owner y reviewer distinto cuando sea posible. Paralelismo no divide linealmente el calendario; tras A01 estimar por epic, capacidad, dependencias, riesgo y disponibilidad. Roadmap trimestral revisable; releases por gates, no por fecha.

**Gobernanza:** Product owner aprueba alcance; lead aprueba ADR y contratos; QA certifica gate; responsable legal valida distribución. Cambios de schema/API requieren migración, tests y revisión. Issues con ID, alcance, dependencia, criterio y evidencia; PR pequeño, CI verde y revisión. Cambios no planificados se registran como RFC; no se introducen silenciosamente.

## Primer paquete de trabajo
| Trabajo | Responsable (rol) | Revisor | Evidencia |
|---|---|---|---|
| A00 · contratos, ADR e inventario | Tech lead | QA + PO | Registro, invariantes, acta de aprobación |
| A01 · backend/render e input | Graphics engineer + platform | Lead + QA | Cuatro candidatos, métricas crudas, PNG headless, ADR-0001 |
| V01 · modelo, comandos, bridge | Lead / UI engineer | QA + graphics | pruebas de integración, contrato generado, flujo rectángulo |
| V01 · persistencia | Platform engineer | Lead + QA | round-trip, recuperación, límites, migración |
| V02–V07 · dibujo y animación | Graphics + animation + UI | Lead + QA | fixtures por flujo, revisión de invariantes |
| V08–V12 · rig y composición | Animation + graphics | Lead + artista técnico | rigs y escenas reproducibles |
| V13–V18 · runtime y distribución | Platform + lead | QA + PO + legal | sandbox, compatibilidad, SBOM, release |

Cada issue debe indicar IDs, rutas autorizadas, dependencia y gate, inputs y errores, evidencia y estado. Agentes pueden ejecutar tareas bajo las mismas reglas; no autoaprobar cambios críticos. No abrir dos escritores para el mismo módulo sin acuerdo de integración. Responsables humanos, horas y presupuesto permanecen por asignar. Cierre de gate exige revisión independiente donde sea posible.
