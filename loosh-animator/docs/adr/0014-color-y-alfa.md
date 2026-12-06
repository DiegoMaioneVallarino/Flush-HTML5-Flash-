# ADR-0014 · Color y alfa
**Estado: propuesta; A01 pendiente de aprobación.** Dependencias: 0001, 0003. Responsable: graphics; revisión: technical artist y QA.

## Contexto y opciones
Mezcla sRGB histórica, mezcla lineal, perfiles ICC. Una política implícita del backend produce imágenes inconsistentes. El fixture de laboratorio contiene exclusivamente colores opacos sRGB.

## Decisión propuesta
Datos authored: color con espacio declarado (sRGB por defecto), alfa recto. Para composición físicamente coherente, convertir RGB a lineal y premultiplicar alfa antes de filtrar/mezclar; deshacer premultiplicación de forma segura en exportación y convertir a espacio destino. Alfa cero: RGB de salida canónico cero. Perfil legacy sRGB explícito para proyectos que necesiten esa apariencia; no mezclar políticas por backend. Los modos artísticos de mezcla tendrán dominio definido por operación. PNG con espacio sRGB declarado para A01. ICC y formatos wide-gamut quedan para validación posterior; no asumir que todo perfil importado es sRGB.

## Evidencia y consecuencias
`flush-render` v0.0.12 escribe RGBA8 opaco; no implementa mezcla lineal, ICC ni alfa parcial. Probar gradientes, bordes semitransparentes, conversiones, máscaras y round-trip antes de V10. La equivalencia de píxeles opacos no valida composición. Reversión: conservar valores authored y versión de política; migración explícita y nuevas referencias aprobadas.
