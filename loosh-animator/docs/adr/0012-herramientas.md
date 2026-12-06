# ADR-0012 · Herramientas e input
**Estado: propuesta; pendiente de validación A01/V01.** Dependencias: 0003, 0004, 0011.

## Decisión propuesta
Herramientas registradas por Txx con schema de opciones, ciclo idle/armed/preview/commit/cancel, captura explícita de puntero y dominio de selección. El foco y el contexto resuelven el despacho; un campo editable no dispara atajos del canvas. Escape, pérdida de captura y cierre de documento cancelan previews; mouseup confirma una transacción. La vista y las selecciones de sesión no generan historial documental. No guardar documento editable en React.

## Evidencia y reversión
Mockup previo valida apariencia, no el contrato del motor. Pruebas de presión, IME, teclado, puntero fuera de viewport y 20 muestras→1 transacción en V01. Cambiar adaptación de eventos sin cambiar comandos o esquema de propiedades. Aprobación pendiente.
