# FLUSH · Distribución y licencia

Estado: propuesta; no autoriza publicación comercial ni distribución pública. La decisión se registra en [ADR-0023](../adr/0023-licencias-y-contribuciones.md).

**Licencia propuesta:** MPL-2.0 para código propio de editor/motor/runtime (copyleft a nivel de archivo); SDK y ejemplos según ADR-0023. DCO como mecanismo de contribución propuesto; contratos de personal deben definir derechos de código, terceros y entrega al repositorio. Revisión jurídica antes de publicar. FFmpeg tiene condiciones distintas según build y componentes GPL como libx264 [3]; patentes y fuentes requieren evaluación independiente. No incorporar dependencias sin licencia y versión auditadas.



- La entrega offline contiene React y TypeScript de terceros; conservar avisos y licencias ya incluidos en `public/vendor/` y `tools/`. Inventariar versiones y procedencia antes de distribuir. No se concede licencia nueva sobre material de terceros.
- MPL-2.0 para código propio y DCO son propuestas, no decisión jurídica cerrada. No crear `LICENSE` afirmando aprobación sin autorización. El inventario sitúa su entrega en V18 o antes si se publica código.
- Auditar dependencias transitivas, fuentes, formatos, codecs, assets de prueba, builds y patentes aplicables. FFmpeg/x264 requieren evaluación según build y jurisdicción. No adoptar dependencias productivas antes de revisar compatibilidad y atribución.
- Entrega V18: instaladores, firma cuando aplique, SBOM, política de actualización/rollback y documentación. Sin cuenta obligatoria para funciones esenciales.

Pendientes: responsable legal por asignar; elección final de licencia/SDK y contribución; revisión de redistribución del prototipo. Esta ficha no es asesoramiento jurídico.
