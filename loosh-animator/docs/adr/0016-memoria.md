# ADR-0016 · Memoria
**Estado: propuesta; A01 pendiente de aprobación.** Dependencias: 0001, 0002, 0018. Responsable: engine/graphics; revisión QA.

## Opciones y decisión propuesta
Documento autoritativo y recursos authored no se desalojan sin almacenamiento seguro. Evaluación, teselación, texturas, render targets y previews son derivados, con claves de revisión, tiempo y configuración. Historial y simulaciones tienen presupuesto separado. Usar contabilidad por categoría, LRU de derivados no fijados y leases durante trabajos; liberar recursos GPU tras completar el uso. Rechazar asignación que excede cuotas con error recuperable y posibilidad de reducir resolución. No expulsar datos sin guardar.

## Alcance A01
Plan CPU con máximo 16,777,216 píxeles (64 MiB RGBA8), 100,000 rectángulos y 134,217,728 píxeles de pintura acumulada tras clipping. Validar antes de asignar el buffer. Las cuotas no acotan todo el proceso ni buffers del codificador. El backend final deberá medir máximos RAM/VRAM, picos, cachés y concurrencia; definir cuotas ajustables por dispositivo antes de producción. No se ha medido la GTX 1050.

## Pruebas y reversión
Dimensiones extremas, overflow, región fuera de escena, presión de caché y recuperación de dispositivo. Los límites iniciales son de laboratorio; revisar según benchmark sin alterar schema authored.
