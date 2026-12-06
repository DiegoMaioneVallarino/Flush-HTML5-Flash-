# FLUSH LAB · slint
Prototipo de A01, no parte del editor. Las versiones directas de dependencias son una propuesta de ensayo, no selección de plataforma ni matriz de seguridad para producción. Cargo/npm generan lockfiles al instalar; conservarlos para repetir las mediciones. Desde la raíz de FLUSH, en CMD:

```cmd
cargo run --release -p flush-lab-slint
```

Renderer winit/FemtoVG explícito. Copiar JSON desde terminal. Requiere Rust, soporte gráfico y librerías del sistema. No mide presión de tableta.

Escoge carga 100/1000/10000 y estático/animado, pulsa Medir, espera 120+300 actualizaciones sin interacción y guarda el resultado. Repite según `benchmarks/lab/protocolo.md`. Comprueba texto/IME y puntero fuera de la serie. Anota plataforma y backend reales, fallos y si hay aceleración por software. La ventana debe mostrar los 960×540 completos. No hay exportador PNG nativo todavía; para web el botón PNG genera solo el fixture estático en Canvas2D. No hay mediciones certificadas de este candidato en la entrega.
