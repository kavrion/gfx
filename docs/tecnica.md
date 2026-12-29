# kernel-gfx — documentación técnica

**Versión:** 0.7 · **Estado:** primitivas F4, renderizador de texto F4.0,
modelo neutral DRM/KMS F4.1 M3, entrada neutral F4.2 y compositor software
F4.3 core implementados y testeados en host; **59 unit + 25 integración = 84
tests**. La uAPI Linux DRM/input (`DRM_IOCTL_*`, `drm_*`, `DRM_*`,
`input_event` 24 B, `EVIOC*`, `EV_*`, codecs y conversiones) y el master/auth
DRM (`dispatch/io/drm/master.rs`) viven en `abi-linux/src/dispatch/io/{drm,input}/`;
este crate conserva solo el modelo neutral, los códigos internos hardware y la
cola de entrada. El keymap ASCII/terminal se movió a
`repos/services/src/console/keymap.rs`.

Este archivo es el índice de la documentación técnica. El contenido de diseño
vive en `docs/tecnica/`, una página por tema; cada página conserva la
numeración original de secciones.

## Páginas

| Página | Qué contiene |
|---|---|
| [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) | §1 Propósito, §2 Capa y dependencias, §3 Modelo y §4 Framebuffer y rectángulos. |
| [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) | §6 DRM/KMS: contrato ioctl x86_64 en `abi-linux`, límites, `MockDrm` y glue de `/dev/dri/card0`. |
| [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) | §7 Entrada: tipos neutrales, cola acotada, keymap en `services` y límites. |
| [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) | §5 Damage tracking y §8 Compositor: ventanas, clipping, widgets y presentación en userland. |
| [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) | §9 Renderizador de texto: fuente 8x16, `TextGrid`, ANSI, `FbSurface` y glue futuro. |
| [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) | §10 Rendimiento, §11 Testing y §12 Limitaciones y próximos pasos. |

## Regla de lectura

1. Abre la página del tema que necesites; las referencias `§N` de otras páginas
   apuntan a la numeración original que se conserva en cada archivo.
2. Para localizar un cambio por tarea, usa el mapa de [`README.md`](README.md).
3. Para saber en qué archivo vive el código, usa [`estructura.md`](estructura.md).

## Navegación

- [`README.md`](README.md): portal, inventario y mapa por tareas.
- [`estructura.md`](estructura.md): árbol del crate y reglas de dependencia.
- Páginas de dominio: [01](tecnica/01-modelo-framebuffer.md),
  [02](tecnica/02-drm-kms-uapi.md), [03](tecnica/03-input-evdev.md),
  [04](tecnica/04-compositor-damage.md), [05](tecnica/05-texto-fuente-fb.md) y
  [06](tecnica/06-rendimiento-tests-limites.md).
