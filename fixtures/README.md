# FLUSH · Procedencia y control de fixtures

Estado A00: catálogo y política; todavía no se han generado las escenas binarias ni los PNG. No utilizar capturas de la UI como golden de motor.

| Hito | Ruta prevista | Entrada / resultado esperado |
|---|---|---|
| A01 | lab/escena-base.json | Escena sintética común para cuatro candidatos; mismas dimensiones y datos |
| A01 | ../tests/referencia/escena-base.png | PNG headless revisado con backend, perfil y tolerancia registrados |
| V03 | escenas/dos-claves.flush | Rectángulo X=0→100; lineal en punto medio 50; step sin interpolar |
| V05 | escenas/pelota.flush | Hold reutiliza dibujo; hueco transparente, sin solapamientos |
| V06 | escenas/personaje.flush | Instancias comparten definición; override local |
| V07 | escenas/textura.flush | Pincel y undo por tiles restauran píxeles |
| V08 | escenas/caminata.flush | FK y pesos válidos; exportación de ciclo |
| V10 | escenas/sombra.flush | Máscara y sombra, salida correcta |
| V11 | escenas/confeti.flush | Semilla fija y seek reproducible dentro de tolerancia |
| V12 | escenas/voz-y-camara.flush | Voz y cámara sincronizadas |
| V13 | escenas/saludo-interactivo.flush | Evento cambia estado y activa saludo |

V01 y V02 usan datos sintéticos programáticos en pruebas del motor previstas en inventario; V04 hebilla con hueco y V09 codo también tienen pruebas específicas. V16 usará recursos externos con permisos documentados.

Por cada fixture real registrar autor/procedencia, licencia/autorización, versión de schema, hash, generador y parámetros/semilla, backend/perfil de color, resultados esperados y criterio/tolerancia. No importar material propietario sin permiso ni incrustar fuentes sin licencia. Preferir geometría, sonidos y textos sintéticos propios. Los fixtures inválidos se identifican y aíslan para fuzzing; no deben ejecutar scripts. Golden se actualiza solo mediante revisión visual/numérica, no automáticamente para ocultar regresiones. QA y artista técnico aprueban resultado; lead revisa contrato. Los paths de la tabla son futuros; no se han creado falsos binarios.
