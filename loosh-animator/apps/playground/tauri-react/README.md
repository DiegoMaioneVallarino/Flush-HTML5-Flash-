# FLUSH LAB · tauri-react
Prototipo de A01, no parte del editor. Las versiones directas de dependencias son una propuesta de ensayo, no selección de plataforma ni matriz de seguridad para producción. Cargo/npm generan lockfiles al instalar; conservarlos para repetir las mediciones. Desde la raíz de FLUSH, en CMD:

```cmd
cd apps\playground\tauri-react && npm install && npm run lab
```

Requiere Rust, MSVC C++ build tools y WebView2 en Windows. En Linux requiere bibliotecas WebKitGTK y dependencias Tauri. El selector WebGPU prueba el adaptador real; si no hay soporte, seleccionar Canvas2D. No instalar desde la raíz.

Escoge carga 100/1000/10000 y estático/animado, pulsa Medir, espera 120+300 actualizaciones sin interacción y guarda el resultado. Repite según `benchmarks/lab/protocolo.md`. Comprueba texto/IME y puntero fuera de la serie. Anota plataforma y backend reales, fallos y si hay aceleración por software. La ventana debe mostrar los 960×540 completos. No hay exportador PNG nativo todavía; para web el botón PNG genera solo el fixture estático en Canvas2D. No hay mediciones certificadas de este candidato en la entrega.
