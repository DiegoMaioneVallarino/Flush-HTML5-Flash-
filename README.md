# FlashStudio Lab 0.1

Editor experimental inspirado en Macromedia Flash 8. JavaScript, HTML, CSS y WebGL sin paquetes ni servicios externos. Escenario lógico de 960 × 540.

## Ejecutar

Servir `dist/` con cualquier servidor estático, por ejemplo `python -m http.server 8080 --directory dist`, y abrir localhost:8080.

## Funcionalidades

- Seleccionar, mover y redimensionar objetos. Editar posición, tamaño, rotación y opacidad.
- Rectángulos, elipses, dibujo libre, texto e imágenes importadas.
- Capas con visibilidad, bloqueo, orden y duplicación.
- Timeline de hasta 240 fotogramas; claves de transformación y curvas lineal, suave o constante.
- Símbolos con definiciones compartidas y timelines locales repetidos. Se pueden anidar símbolos; no se permite insertar un símbolo dentro de sí mismo.
- Acciones predefinidas al clic de instancias de la escena: salto, giro, pulso, pausa o reinicio.
- Guardado local, archivo de proyecto JSON `.flash`, importar proyecto, deshacer y rehacer.
- Exportación HTML autocontenida con imágenes y runtime incluidos. Vista previa utiliza exactamente el mismo documento exportado, dentro de un iframe aislado.

## Arquitectura

- `dist/runtime.js`: interpolación, matrices afines, dibujo de assets, caché de texturas, scene graph, renderer y reproductor.
- `dist/app.js`: modelo, editor, historial, persistencia, importación y exportación.
- `dist/style.css`: interfaz adaptable; optimizada para escritorio.

WebGL se solicita al abrir un renderer. Si no está disponible, se usa Canvas 2D y la interfaz indica el motor real. Los assets se rasterizan a texturas cacheadas; no es un motor vectorial con teselación. Se dibuja al cambiar la escena, al reproducir o durante una interacción. La pestaña oculta suspende la actualización de la animación. Las matrices del scene graph permiten instancias con transformaciones y timelines locales independientes.

## Límites actuales

No compatibilidad FLA/SWF/ActionScript, scripting libre, audio, Bézier editable, máscaras, selección múltiple ni exportación de vídeo. El evento de clic se resuelve en las instancias de primer nivel. Un símbolo nuevo conserva la animación externa en la instancia; su contenido empieza sin animación. El guardado automático pertenece al navegador y puede alcanzar su cuota con imágenes grandes; conviene descargar el proyecto. Reducir la duración recorta las claves posteriores (se puede deshacer).

## Verificación

Sintaxis con `node --check`; comprobaciones del runtime con `node tests/runtime.test.cjs`. Pruebas visuales de edición, símbolos anidados y vista previa en navegador remoto; ese entorno no ofrece WebGL y usa el respaldo Canvas 2D. La ruta GPU requiere validación adicional en un navegador con WebGL.
