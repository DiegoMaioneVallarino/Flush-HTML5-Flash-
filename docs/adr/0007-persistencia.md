# ADR-0007 — Persistencia
Estado: propuesta V01 parcial (v0.0.19); aceptación nativa pendiente.

Contexto: la especificación exige ZIP .flush versionado, integridad, guardado atómico, backup, journal y migraciones. El documento actual usa snapshot JSON completo con IDs persistentes y validador de invariantes.

Alternativas: JSON suelto (simple, no cumple contenedor); ZIP con snapshot y manifiesto (subconjunto inicial); contenedor modular de escenas y blobs (destino completo). Se propone ZIP almacenado, exactamente manifest.json y project.json, SHA-256 del snapshot, límites de tamaño, sin extracción ni red. Las escenas aún viven dentro de project.json. No se admite material embebido sin bytes; referencias externas se conservan como metadata sin resolverlas. Versiones distintas se rechazan. El snapshot preserva componentes opacos, no los ejecuta.

El host elige ruta al arrancar. El navegador solicita guardar revisión confirmada, sin ruta. El guardado comprueba fingerprint anterior, lock cooperativo, temporal en mismo directorio, sync, reapertura validada, backup previo y reemplazo por rename; primera creación usa hard link create-only. La recuperación es explícita hacia copia nueva. Una caída puede dejar .lock o temporales: comprobar que no existe escritor antes de retirarlos manualmente. No se garantiza durabilidad ante pérdida eléctrica en Windows; probar NTFS local, no carpetas de red. El historial no se persiste. Journal incremental, autosave, migraciones reales, blobs, Save As y diálogo abrir/cerrar siguen pendientes. No cerrar V01 hasta pruebas nativas y E2E, incluidas fallas de disco y reemplazo en Windows.

Reversión: conservar el original y .bak, nunca migrar en sitio. La interfaz offline sigue disponible. No prometer compatibilidad con formatos futuros sin fixtures.

### Extensión provisional v0.0.27
El snapshot y manifiesto se versionan a 3 por `vector_path`. Migración 1/2 únicamente sin paths; escrituras nuevas requieren lector 3. No se certifica la migración ni la reapertura hasta las pruebas nativas.

### Revisión experimental v0.0.29
Schema 4 incorpora metadatos paramétricos; migra esquemas 1–3 sin esos metadatos. El cache cúbico debe corresponder a los parámetros. No abrir ni reescribir con lectores antiguos. Prueba nativa de reapertura pendiente.

### Revisión experimental v0.0.40

Snapshot y manifiesto 6 para `Paint::Gradient`; lector admite 1–5 compatibles y rechaza gradientes bajo etiquetas antiguas. El perfil de ancho de esquema 5 sigue admitido. Pruebas JSON y exportación escritas, pendientes de ejecución.
