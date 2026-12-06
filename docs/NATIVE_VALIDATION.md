# Consolidación nativa · v0.0.24

El primer roadmap (v0.0.4–v0.0.23) terminó sus entregas, **no** su aceptación. No se cambia la interfaz, los comandos ni el formato de archivo en este corte. El objetivo es obtener evidencia reproducible antes de extender V04.

## Ejecutar desde CMD de Windows

```cmd
cd /d C:\Users\diext\loosh-animator && python scripts/validate-native.py
```

No requiere `npm install`. Necesita Python, Node, Rust y el linker MSVC; Cargo puede descargar dependencias de los crates de motor. `rust-toolchain.toml` fija Rust 1.90.0; rustup puede intentar instalarlo si falta. Si todas las dependencias ya están en caché, se puede añadir `--offline` para Cargo (no controla rustup). Para comprobar únicamente regresiones JS y pruebas del verificador: `python scripts/validate-native.py --node-only`.

Cada ejecución crea una carpeta nueva `target/native-validation/run-…/` (ignorada por Git), con `report.json`, logs por etapa y, si la compilación llega a término, ejecutables bajo `build/debug/examples/`. El workspace temporal contiene una copia de los 11 crates del motor y la escena de referencia; no incluye los laboratorios egui/Slint/Tauri/Electron. No modifica el Cargo.toml raíz ni el lockfile del proyecto. Cargo genera un lockfile del workspace aislado, que se conserva junto al informe. La primera etapa Cargo puede resolver paquetes; los builds siguientes usan `--locked`. Se registra hash de fuentes Rust copiadas y de ese lockfile. El resultado del núcleo aislado no certifica que el workspace completo de escritorio compile. La copia por ejecución ocupa espacio en disco; conservar el informe, logs y lockfile para reproducir, y borrar carpetas antiguas manualmente cuando no sean necesarias.

| Etapa | Evidencia | Dependencia |
| --- | --- | --- |
| 01-node | 92 regresiones Node + 4 pruebas Python del verificador | Node/Python |
| 02-toolchain | Versiones rustc/cargo | Rust |
| 03-core | Pruebas directas sin dependencias, sin repetir JS | 02 |
| 04-cargo-engine | Cargo test de los 11 crates con wire, JSON, persistencia, render, V01–V03 | 03 |
| 05-build-hosts | bridge_host, export_png y headless | 04 |
| 06-reference-png | Tres comparaciones de píxeles con baseline Node | 05 |
| 07-bridge-hierarchy | Protocolo, rectángulos, traslado, agrupación y transformaciones | 05 |
| 08-persistence | Guardado, reapertura, conflicto y backup | 05 |
| 09-animation-export | Dos claves, reapertura y 25 PNG; inspección de tres fotogramas | 05 |

Las tres últimas etapas y las referencias son independientes entre sí una vez compilados los hosts. Cada comando registra su salida y código de retorno. `passed` significa que terminó con código cero; `failed` indica fallo o timeout, `blocked` ejecutable ausente, `skipped` etapa deshabilitada o prerrequisito no superado. Si una etapa requerida no pasa, el verificador termina con código distinto de cero. `--node-only` no valida el motor y lo indica en `mode`. La fixture `dos-claves.flush` se crea solamente después del smoke de animación/exportación; no se sobrescribe la fixture canónica. Se imprime un comando de arranque para el archivo temporal de prueba. No se usan archivos personales.

## Aceptación visual y A01 (manual)

- V01: `tests/aceptacion/v01-objeto.md`.
- V02: `tests/aceptacion/v02-anidacion.md`.
- V03: `tests/aceptacion/v03-dos-claves.md`; utilizar el host y la fixture del informe (o una copia de prueba). Comprobar timeline, curvas, reproducción, persistencia y PNG.
- A01: `benchmarks/lab/protocolo.md` y los README de los cuatro candidatos. Ejecutar las series en hardware real, conservar sus datos originales y completar `resultados.csv` únicamente con mediciones efectivas. A01 no queda cerrado por el verificador: falta decisión y aprobación de backend/GUI y fallback, además de evidencia de rendimiento y entrada. El workspace completo debe validarse por separado.
- A00: las ADR y contratos siguen pendientes de aprobación; no promover a aceptados automáticamente.

## Registro y diagnóstico

Compartir `report.json` y el log de la primera etapa que falle; no hace falta repetir toda la salida. Si falla una prueba posterior a la compilación, revisar también su log independiente. El informe no es una certificación de rendimiento ni de seguridad, ni sustituye una prueba en Chromium o Windows. No debe contener tokens o credenciales; revisar rutas locales antes de compartir. El editor offline `npm run dev` permanece disponible aunque la validación esté bloqueada.
