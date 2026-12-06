# ADR-0022 · Interoperabilidad
**Estado: propuesta; requiere aprobación antes de V04.**

Definir subsets versionados y matrices de capacidad para SVG, PNG, video y futuros Lottie/formatos externos. Conservar el documento authored; exportar por revisión fija, sin mutar datos. Rechazar capacidades sin representación o presentar pérdidas explícitas y consentimiento antes de convertir. PNG V03 se limita a rectángulos afines, relleno/contorno sólido, alpha normal; no antialiasing ni equivalencia certificada SVG.

## Evidencia y reversión
A01 sigue abierto. Verificar round-trip y fixtures por formato, perfiles de color, fallbacks de fuente y límites de archivos. Los adaptadores de formato son independientes y pueden sustituirse sin migrar los datos authored.
