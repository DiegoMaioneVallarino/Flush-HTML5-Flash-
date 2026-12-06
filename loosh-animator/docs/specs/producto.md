# FLUSH · Contrato de producto (A00)

Estado: propuesta baseline 2.0 para aceptación por producto, lead y QA. Fecha de paquete: 27-11-2026. Fuentes: [especificación](../ENGINEERING_SPEC.md), [revisión](../ENGINEERING_SPEC_REVISED.docx), [inventario](../PROJECT_STRUCTURE.md). Si hay conflicto, registrar RFC/ADR; no modificar IDs ni alcance de forma silenciosa.

## Mandato
**Estado:** propuesta técnica para aprobación (baseline 2.0). Fecha: 24 de noviembre de 2026. Audiencia: dirección de producto, arquitectura, ingeniería, QA y responsables de contratación. No describe software ya implementado.

FLUSH es un editor de animación 2D gratuito, local-first y multiplataforma. Combina dibujo directo y símbolos de Adobe Animate con exposiciones, rigging y composición por nodos de Harmony. Añade materiales programables y un runtime interactivo. El editor y el runtime se construyen sobre un núcleo compartido, pero no comparten el formato de distribución.

**Resultados obligatorios de 1.0**
- Crear ilustraciones vectoriales y rasterizadas, editar objetos anidados, producir animación tradicional y cut-out, reutilizar personajes, componer efectos y renderizar una escena audiovisual sin depender de servidores.
- Exportar imágenes, secuencias y video; importar SVG, PNG, PSD (subconjunto documentado), audio y fuentes autorizadas; exportar SVG y Lottie compatibles y un paquete runtime compilado.
- Permitir interactividad mediante eventos, parámetros y máquinas de estado; extender el sistema con nodos y herramientas declaradas, sin acceso indiscriminado al motor.
- Mantener el documento editable, recuperación ante fallos, interoperabilidad documentada, compatibilidad con proyectos antiguos y rendimiento medido sobre hardware de referencia.

**Fuera de alcance 1.0:** modelado/escultura 3D, edición de video generalista, DAW, IA generativa, colaboración multiusuario en tiempo real, compatibilidad completa FLA/ActionScript/Harmony, marketplace comercial, simulaciones 3D. No se promete paridad absoluta con los productos de referencia.

**Principios normativos:** DEBE indica requisito obligatorio; DEBERÍA, recomendación con excepción documentada; PUEDE, opción. Una decisión propuesta no se considera validada hasta superar su puerta de aceptación. Toda expansión que altere contratos fundamentales exige ADR y aprobación.

**Productos:** Flush Editor (autoría), Flush Engine (biblioteca Rust headless) y Flush Runtime (reproductor compilado). No se permite que una función esencial dependa de una suscripción o cuenta. La gratuidad no equivale a ausencia de costes de mantenimiento.

## Entregas verticales
Los hitos entregan flujos completos. Cada uno incluye código, tests, demo reproducible, documentación, benchmark pertinente y revisión de arquitectura. Cada subfunción recibe issue con ID de comando/herramienta/panel y aceptación; los hitos no son sprints de duración fija.

| Hito / dependencia | Entregable y aceptación verificable |
|---|---|
| A00 — Especificación | Aprobar alcance, ADR críticos, schema inicial, catálogo, fixtures y plan de contratación. Sin código productivo obligatorio. |
| A01 — Lab / A00 | Comparar candidatos, seleccionar backend/GUI y establecer matriz de rendimiento. PNG headless del fixture. |
| V01 — Objeto / A01 | Abrir editor, crear rectángulo, seleccionar/mover, undo/redo, guardar y reabrir. DOC, SEL, TRF, VEC básicos; P01/P02/P24. |
| V02 — Anidación / V01 | Capas, grupos, entrar/salir, reparent, pivote, escala/rotación, snap, alineación, outliner. Mantener mundo y round-trip. |
| V03 — Animación / V02 | Rectángulo con 2 keyframes, timeline, curvas lineal/step, play/seek, export secuencia PNG; reabrir y reproducir igual. |
| V04 — Dibujo / V03 | Ilustración vectorial con paths, pincel, regiones, booleanas, gradientes, paletas, texto, art layers y PNG/SVG subset. |
| V05 — Tradicional / V04 | Pelota rebotando frame a frame, exposures/Element, onion skin, X-Sheet, sustitución, holds y vacíos. |
| V06 — Símbolos / V05 | Personaje con boca/ojos reutilizables, timeline anidada, remapeo, Make Unique, overrides, curvas completas, library. |
| V07 — Raster / V05 | Pincel y goma por tiles, presión, máscaras de selección, flood fill, dibujo raster animado, undo y round-trip. |

**Release 0.3:** V01–V06 completos, V07 puede formar parte de la siguiente beta según decisión de producto; no se anuncia raster si no pasa su gate. Aceptación pública: usuario nuevo crea una animación de 5 s, guarda, reabre y exporta sin intervención del equipo.

Las primeras slices implementan interfaces reales de documento, tiempo y evaluación, no mocks que deban sustituirse. Los motores futuros pueden tener implementaciones mínimas, pero su contrato persistente está validado desde el primer round-trip.

| Hito / dependencia | Entregable y aceptación verificable |
|---|---|
| V08 — Cut-out / V06 | Walk cycle con esqueleto, FK, bind y pesos; pose base y export. |
| V09 — Rig avanzado / V08 | IK, limits, curve/mesh/envelope/pins, morph, controladores y biblioteca de poses; bake reversible. |
| V10 — Composición / V06,V09 | Grafo tipado con máscaras, capas, efectos, blend; diagnóstico de ciclos y nodos fallidos. |
| V11 — Procedural / V10 | Shader material, partículas, fuerzas, semilla, caché/seek y export determinista dentro de tolerancia. |
| V12 — Producción / V07,V10 | Escena audiovisual con cámara 2.5D, parallax, clips, lip-sync manual y video sincronizado. |
| V13 — Interactivo / V06,V10 | Inputs, eventos y estados con transiciones; expresiones y preview controlado. |
| V14 — Runtime / V13 | Compilar .flushrt, reproducir en host sin editor; capability manifest y diagnósticos. |
| V15 — Extensiones / V14 | SDK, sandbox, plugin de nodo y propiedad; compatibilidad y preservación de datos. |
| V16 — Interoperabilidad / V12,V14 | Importar SVG/PNG/PSD subset; export Lottie/SVG, informe de pérdidas, presets; fixtures externos. |
| V17 — Beta / V01–V16 | Matriz de plataformas, fuzz, migraciones, perfiles, accesibilidad, seguridad y casos de producción completos. |
| V18 — 1.0 / V17 | Binarios firmados donde aplique, instalador, docs, licencia, SBOM, soporte y rollback; sin bloqueadores críticos. |

**Release 0.6:** V07–V10 completados, flujo cut-out y composición probado. **Release 1.0:** V11–V18 completados, sin funciones esenciales ficticias ni dependencia remota obligatoria.

Dependencias cruzadas se revisan por ADR: la integración audiovisual y runtime puede avanzar en paralelo después de estabilizar sus contratos. V16 amplía formatos, pero PNG y subset SVG se prueban temprano. No se posterga rendimiento, persistencia, recuperación, licencias ni pruebas a V17; V17 endurece y consolida.

## Inventarios congelados para revisión
- 255 IDs de operación, 20 familias: [registro legible por máquinas](comandos.json).
- 36 herramientas T01–T36 y 26 paneles P01–P26 (especificación §§11–14); conservar identificadores incluso si cambia la GUI.
- Los seis workspaces y las preferencias de la v0.0.9 son UI provisional; no prueban V01 ni el backend.
- 25 ADRs previstos; A00 redacta los 11 que exige el inventario. Los restantes se resuelven en sus hitos, sin generar archivos vacíos.
- El inventario de 337 rutas incluye alternativas de plataforma; no se crean todas por adelantado.

## Puerta A00 (no confundir entrega con aprobación)
| Evidencia | Estado |
|---|---|
| Alcance, modelo inicial, catálogo y flujo V01 | Redactados; revisión pendiente |
| ADR críticos | Propuestos; aprobación pendiente |
| Procedencia de fixtures | Política definida; binarios aún no creados |
| Responsables y plan | Roles propuestos; responsables humanos por asignar |
| Licencia | Propuesta; revisión jurídica pendiente |
| Backend | Abierto; A01 |

Para aprobar: PO firma alcance/flujo; lead revisa contrato y ADR; QA valida casos y reproducibilidad; responsable legal valida política y licencia. Las firmas no se inventan. V01 productivo bloqueado hasta A00 y A01 aceptados. El laboratorio A01 se puede preparar con contratos propuestos para recolectar evidencia, no comprometer plataforma.
