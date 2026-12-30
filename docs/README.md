# kernel-gfx — documentación

Esta carpeta documenta `kernel-gfx`, el crate de primitivas gráficas puras del
kernel: framebuffer lineal, rectángulos, damage tracking, modelo neutral
DRM/KMS con dispositivo mock, eventos de entrada neutrales, compositor software
y renderizador de texto (fuente 8x16, grid ANSI y blitting sobre framebuffer). El índice no repite
el diseño de las páginas de `tecnica/` ni el árbol de `estructura.md`; ayuda a
localizar el módulo, la sección y la prueba de cada cambio.

> **Actualización 2026-12-30:** la uAPI Linux (números `DRM_IOCTL_*`, structs
> `drm_*`, `input_event`, `EVIOC*`, códigos/tablas UAPI y codecs wire) y el
> master/auth DRM (`master.rs`) viven en el crate `abi-linux`
> (`dispatch/io/drm` y `dispatch/io/input`). Este crate conserva el modelo
> neutral: objetos/modos/framebuffers/planos/eventos DRM y eventos/cola/códigos
> internos de entrada, sin master/auth ni `MOCK_MAGIC`; el keymap ASCII/terminal
> se movió a `repos/services/src/console/keymap.rs`. El servicio DRM mantiene
> lifecycle/VT hooks, números de nodo configurables y, como residual, las rutas
> de nodo y el formateo sysfs de conectores/DPMS.

## Qué es esta carpeta y cómo usarla

`docs/` separa tres responsabilidades:

- `tecnica.md`: índice de las páginas técnicas y regla de lectura.
- `tecnica/`: modelo/framebuffer, DRM/KMS, entrada, compositor/damage, texto y
  rendimiento/tests/límites.
- `estructura.md`: organización de `src/`, mapa de módulos, dónde añadir código
  y qué no debe entrar.
- `README.md` (este archivo): portal de navegación y mapa por tareas.

Rutas de lectura recomendadas:

| Perfil | Orden |
|---|---|
| Consumir la API desde `kernel` | [`03-uso-rapido.md`](03-uso-rapido.md) → [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §3-§4, [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6, [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 y [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 → módulo concreto |
| Implementar la consola GOP | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 → `../src/text.rs` y `../src/fb_surface.rs` |
| Cambiar la fuente | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1 → `../src/font.rs` → `NOTICE` |
| Añadir una primitiva | `estructura.md` «Un primitivo gráfico nuevo» → [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 y [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 |
| Implementar un backend DRM | `estructura.md` «Un driver» → [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6 |
| Usar el mock de dumb scanout | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.4 → `../src/drm/mock.rs` |
| Integrar `/dev/dri/card0` | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.5 → [`05-drm-kms.md`](05-drm-kms.md) |
| Añadir una feature del compositor | `estructura.md` «Una feature del compositor» → [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 |
| Revisar límites | [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §12 → `estructura.md` «Qué no debe entrar» |

Convenciones: documentación en español; identificadores y comentarios técnicos
en inglés; sin `unsafe` (`#![forbid(unsafe_code)]`); sin crates externos ni
dependencias del workspace.

## Inventario de documentos

| Documento | Propósito | Contenido | Cuándo usarlo | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` | Primera lectura | Enlaces |
| [`tecnica.md`](tecnica.md) | Índice técnico | Tabla de páginas, regla de lectura y navegación | Para elegir la página del tema | Tabla de páginas |
| [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) | Modelo y base | Propósito, capa/dependencias, modelo y framebuffer/rectángulos | Antes de tocar píxeles o rectángulos | §1-§4 |
| [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) | DRM/KMS | Contrato ioctl x86_64, límites, `MockDrm` y glue de `/dev/dri/card0` | Antes de implementar o revisar un ioctl o el mock | §6 |
| [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) | Entrada | Tipos neutrales, cola acotada, keymap en `services`, límites y glue del kernel | Antes de tocar la cola o la entrada | §7 |
| [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) | Damage y compositor | Damage tracking, ventanas, clipping, widgets y presentación en userland | Antes de cambiar el render o una feature del compositor | §5 y §8 |
| [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) | Texto | Fuente 8x16, `TextGrid`, ANSI, `FbSurface` y glue futuro | Antes de tocar la fuente, el grid o el blitting | §9 |
| [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) | Calidad | Rendimiento, testing y limitaciones/próximos pasos | Antes de medir, añadir tests o revisar límites | §10-§12 |
| [`estructura.md`](estructura.md) | Organización del crate | Árbol, responsabilidad por archivo, mapa de módulos, dónde añadir código, tests y límites | Antes de añadir un módulo, tipo DRM o feature del compositor | Responsabilidad de cada archivo, Mapa de módulos, Dónde añadir código nuevo, Dónde van los tests, Qué no debe entrar |
| `README.md` | Portal de navegación | Inventario, tareas, módulos, contratos, tests y deuda | Para orientarse rápido | Este documento |

Referencias primarias fuera de `docs/`:
[`../src/lib.rs`](../src/lib.rs) (módulos y re-exports),
[`../Cargo.toml`](../Cargo.toml) (sin dependencias) y los módulos de `../src/`.

## Páginas del README raíz

El README raíz es un índice breve. El contenido que alojaba está en:

| Página | Contenido |
|---|---|
| [`01-proposito.md`](01-proposito.md) | Propósito, alcance y dependencias. |
| [`02-modulos.md`](02-modulos.md) | Tabla de módulos y organización de `drm`. |
| [`03-uso-rapido.md`](03-uso-rapido.md) | Ejemplos de consola de texto y dumb scanout. |
| [`04-compositor.md`](04-compositor.md) | Compositor, ventanas, widgets y presentación en userland. |
| [`05-drm-kms.md`](05-drm-kms.md) | uAPI DRM/KMS, rutas libdrm y glue de `/dev/dri/card0`. |
| [`06-limites.md`](06-limites.md) | Límites del renderizador, del compositor y DRM. |
| [`07-estado.md`](07-estado.md) | Estado, implementado, pendiente y límites de entrada. |
| [`08-build-y-tests.md`](08-build-y-tests.md) | Comandos de test, clippy y ubicación de la suite. |
| [`09-licencia-y-referencias.md`](09-licencia-y-referencias.md) | Documentación relacionada, licencia y workspace. |

## Mapa orientado a tareas

| Quiero... | Documento y sección | Código | Verificación |
|---|---|---|---|
| Pintar una ventana en un buffer | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8 | `../src/compositor/` (`Surface`, `Window`, `Compositor::render`) | `compositor::tests`; `tests/compositor.rs` |
| Escribir un píxel en un framebuffer | [`tecnica/01-modelo-framebuffer.md#4-framebuffer-y-rectángulos`](tecnica/01-modelo-framebuffer.md#4-framebuffer-y-rectángulos) §4 | `../src/framebuffer.rs` (`Framebuffer::put_pixel`, `clear`) | `framebuffer::tests` |
| Empaquetar un color Rgb/Bgr | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 | `../src/framebuffer.rs` (`PixelFormat::pack_rgb`) | `framebuffer::tests` y `tests/fb_surface.rs` |
| Imprimir texto en una consola | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9 | `../src/text.rs` (`TextGrid`), `../src/fb_surface.rs` (`FbSurface`) | `tests/text_renderer.rs`; `tests/fb_surface.rs` |
| Añadir controles o ANSI | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.2-§9.3 | `../src/text.rs` (`put_byte`, parser CSI) | Tests de secuencias partidas y controles |
| Cambiar la fuente o el fallback | [`tecnica/05-texto-fuente-fb.md#91-fuente`](tecnica/05-texto-fuente-fb.md#91-fuente) §9.1 | `../src/font.rs` (`FONT_8X16`), `NOTICE` | `tests/text_renderer.rs`; SHA-256 en `NOTICE` |
| Implementar la consola GOP | [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.5 | `FbSurface` + `TextGrid` en `kernel-boot`/`kernel` | Tests de host; e2e en `repos/tests`/`xtask` |
| Recortar o unir rectángulos | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §4 | `../src/rect.rs` (`Rect::intersect`, `union`, `contains`) | `rect::tests` |
| Acumular damage entre frames | [`tecnica/04-compositor-damage.md#5-damage-tracking`](tecnica/04-compositor-damage.md#5-damage-tracking) §5 | `../src/damage.rs` (`DamageTracker`, `DamageList`) | `damage::tests` |
| Implementar ioctls DRM/KMS | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6 | Modelo neutral en `../src/drm.rs`/`../src/drm/model/`; la uAPI Linux (`DRM_IOCTL_*`, structs `drm_*`, codecs y conversiones) vive en `repos/abi-linux/src/dispatch/io/drm/` | `cargo test -p kernel-gfx`; `cargo test -p abi-linux` |
| Probar un dumb scanout | [`tecnica/02-drm-kms-uapi.md#64-mockdrm`](tecnica/02-drm-kms-uapi.md#64-mockdrm) §6.4 | `../src/drm/mock.rs` y `../src/drm/mock/device.rs` (`MockDrm`) | `drm::mock::tests` |
| Integrar `/dev/dri/card0` | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.5 | Implementado en `repos/services/src/drm/` (registro de nodos, lifecycle/VT hooks, números configurables, VMA y permisos) y `abi-linux/src/dispatch/io/drm/` (uAPI, dispatcher y `master.rs` para master/auth); `io::install_device_policy()` fija los números Linux | Tests de `kernel-services`/`abi-linux` y smokes DRM; este crate solo aporta el modelo neutral |
| Añadir virtio-gpu | `estructura.md` «Un driver» | Contrato neutral en `../src/drm.rs`; driver virtio-gpu 2D en `kernel-drivers::virtio_gpu` y `repos/services/src/drm/virtio.rs`/`repos/services/src/virtio_gpu/`; uAPI en `abi-linux` | Implementado en `kernel-drivers`/`kernel-services`; sin smoke en este repo |
| Presentar un frame (page flip o copia) | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §3 y [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.3 | `DrmDevice::page_flip` síncrono en el mock; en `kernel` hay `PAGE_FLIP` con eventos `drm_event_vblank` | `drm::mock::tests`; eventos reales en `kernel` |
| Añadir un backend de entrada | [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 | `../src/input.rs` (`InputEvent` neutral, `EventType`, `EventQueue`, `Modifiers`, códigos hardware); keymap ASCII/terminal en `repos/services/src/console/keymap.rs`; protocolo en `kernel-drivers::virtio_input` y neutralización HID→neutral en `repos/drivers/src/input.rs`; uAPI evdev (`EVIOC*`, `input_event` 24 B) en `abi-linux/src/dispatch/io/input` y servicio en `repos/services/src/input/` | `cargo test -p kernel-gfx`; `cargo test -p abi-linux`; e2e en `kernel` |
| Usar z-order, foco o mover/redimensionar | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.1-§8.3 | `../src/compositor/mod.rs` (`Compositor`, `Window`) | `compositor::tests`; `tests/compositor.rs` |
| Escribir un terminal, editor o panel | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.4 | `../src/compositor/terminal.rs`, `editor.rs`, `monitor.rs` | Tests unitarios de cada widget e integración |
| Redibujar solo el damage | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §5 y §8.2; [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §10 | `../src/compositor/mod.rs` (`Compositor::render`, `copy_screen_to`) | `compositor::tests::damage_*`; `tests/compositor.rs` |
| Presentar la pantalla en un dumb buffer | [`tecnica/04-compositor-damage.md`](tecnica/04-compositor-damage.md) §8.5 | `Compositor::screen` + `copy_screen_to`; DRM fuera del crate | `tests/compositor.rs::screen_to_pitch_aligned_dumb_buffer` |
| Añadir una primitiva (blend, gradiente, texto) | `estructura.md` «Un primitivo gráfico nuevo» | Módulo nuevo en `../src/`; reexport en `../src/lib.rs` | Tests de host con bordes y buffers pequeños |
| Entender tamaños ABI | [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.2 y [`tecnica/03-input-evdev.md`](tecnica/03-input-evdev.md) §7 | uAPI y layouts en `repos/abi-linux/src/dispatch/io/{drm,input}/` y `abi-linux/src/structs.rs`; este crate solo tiene modelos neutrales | Tests de `size_of`/`offset_of!` en `abi-linux` |
| Medir rendimiento | [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §10 | `../src/compositor/mod.rs`, `../src/fb_surface.rs` | No hay `benches/`; objetivos sin medir |
| Revisar límites y dependencias | [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md) §2 y [`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §12; `estructura.md` «Qué no debe entrar» | `../Cargo.toml`, `../src/lib.rs` | `cargo check -p kernel-gfx` |

## Mapa de módulos

| Módulo | Archivo | Responsabilidad | API pública principal | Tests unitarios |
|---|---|---|---|---:|
| `framebuffer` | [`framebuffer.rs`](../src/framebuffer.rs) | Geometría GOP/DRM, escritura de píxeles y empaquetado de color | `Framebuffer`, `PixelFormat`, `GfxError` | 5 |
| `font` | [`font.rs`](../src/font.rs) | Tabla Terminus 8x16 ASCII y fallback | `FONT_8X16`, `FALLBACK_GLYPH`, `glyph`, `is_printable`, constantes 8x16 | 0 (cubierto por integración) |
| `text` | [`text.rs`](../src/text.rs) | Grid estático, controles, ANSI y seam de surface | `TextGrid`, `GridError`, `ConsoleSurface`, `MAX_COLS`, `MAX_ROWS` | 0 (cubierto por integración) |
| `fb_surface` | [`fb_surface.rs`](../src/fb_surface.rs) | Blitting de glifos, cursor y scroll de banda | `FbSurface`, `CURSOR_HEIGHT` | 0 (cubierto por integración) |
| `rect` | [`rect.rs`](../src/rect.rs) | Rectángulos enteros con intersección, unión y contains | `Rect` | 4 |
| `damage` | [`damage.rs`](../src/damage.rs) | Coalescencia de rectángulos sucios y snapshot por frame | `DamageTracker`, `DamageList`, `MAX_DAMAGE_RECTS` | 4 |
| `drm` | [`drm.rs`](../src/drm.rs) + [`drm/model/`](../src/drm/model/) + [`drm/mock.rs`](../src/drm/mock.rs) | Modelo neutral DRM/KMS: modos, formatos, conectores, planes, framebuffers, blobs, eventos, errores sin errno, trait `DrmDevice` y mock; sin master/auth ni `MOCK_MAGIC` (viven en `abi-linux/src/dispatch/io/drm/master.rs`) | `DrmDevice`, `MockDrm`, `DrmError`, `DisplayMode`, `DisplayFormat`, `DumbBuffer`, `FramebufferDesc*`, `PlaneRequest`, `PageFlip`, `VblankRequest`, `DrmEvent`, `BlobData` | 15 |
| `input` | [`input.rs`](../src/input.rs) | Eventos de entrada neutrales (tipo semántico `Syn`/`Key`/`Button`/`Rel`/`Abs`/...), códigos internos hardware, modifiers y cola acotada con batching; sin keymap ASCII/terminal ni UAPI evdev | `InputEvent`, `EventType`, `EventQueue`, `EventRecord`, `key`, `button`, `rel`, `abs`, `Modifiers`, `modifier_for_key` | 2 + 5 integración |
| `compositor` | [`compositor/`](../src/compositor/) | Surfaces, ventanas decoradas z-order, damage parcial, texto, terminal, editor y monitor | `Color`, `Surface`, `Window`, `WindowStyle`, `Compositor`, `Terminal`, `Editor`, `Monitor`, `draw_text` | 29 |

Unitarios: **59**. Integración: **25** (`tests/text_renderer.rs` 11 +
`tests/fb_surface.rs` 5 + `tests/input_queue.rs` 5 + `tests/compositor.rs` 4).
Total: **91 tests de host** (los de layout/uAPI están en `abi-linux`; el keymap
ASCII/terminal y sus 3 tests viven en `services/src/console/keymap.rs`).

## Contratos con el kernel y reglas de dependencia

Dependencias del crate:

```text
kernel-gfx -> (ninguna)
```

El crate no depende de `kavrion-abi` ni de `kernel-core`. Los errores del
dominio son `GfxError`, `DrmError` y `GridError`; no se usa `KernelError` para no
acoplar las primitivas gráficas al TCB.

Contratos que no deben romperse:

- `Framebuffer` describe geometría (`width`, `height`, `stride`, `bpp`,
  `format`, `size`) y escribe en un `&mut [u8]` del llamador. `is_valid()`
  exige dimensiones no nulas, `stride >= width * bpp` y tamaño suficiente.
- `put_pixel` acepta `bpp` 3 o 4 y escribe little-endian; `pack_rgb` solo
  define `Rgb`/`Bgr` y devuelve `None` para `BitMask`/`Unknown`.
- `Rect` usa coordenadas `i32` y tamaño `u32`; `right()`/`bottom()` calculan en
  `i64` para evitar overflow.
- `DamageTracker` acumula hasta 16 rectángulos, fusiona intersecciones e ignora
  rectángulos vacíos; `take()` devuelve un `DamageList` y resetea el tracker.
- La uAPI Linux (`DRM_IOCTL_*`, `drm_*`, `_IOC`, `input_event`, `EVIOC*`) y su
  parseo/codecs viven en `repos/abi-linux/src/dispatch/io/{drm,input}`. Este
  crate no conoce números ni structs ABI Linux.
- `DrmDevice` expone operaciones tipadas neutrales: versión/caps
  (`Capability`/`CapValue`), recursos, CRTC/encoder/connector, dumb,
  framebuffers, SETCRTC, page flip y vblank; los errores son `DrmError` sin
  errno (la personalidad ABI los traduce). No tiene métodos de master/auth ni
  `MOCK_MAGIC`: master/auth, `GET_MAGIC`/`AUTH_MAGIC`, `SET_MASTER`/`DROP_MASTER`,
  lifecycle open/close y VT-switch viven en
  `abi-linux/src/dispatch/io/drm/master.rs` sobre hooks neutrales de
  `services/src/drm/`; los números de nodo (`226/0/128`) son configurables
  desde `abi-linux::dispatch::io::install_device_policy()`.
- `MockDrm` exige pitch alineado a 64, 4096x4096 máximo, presupuesto de dumb
  buffers, handles/fbs acotados, `DisplayFormat::Xrgb8888`/`Argb8888` en
  `ADDFB2` y validación de SETCRTC; devuelve `DrmError`. `get_cap` devuelve
  `CapValue` tipado. No modela master/auth ni `is_master`; esas operaciones
  pertenecen al master Linux de `abi-linux`.
- `InputEvent` es un evento neutral (timestamp, `kind: EventType`, código de
  entrada interno y valor) sin layout ABI (el `input_event` de 24 B y su
  serialización viven en `abi-linux`). `EventQueue` tiene capacidad 256 y
  almacena `EventRecord` con `who`; `read` corta en `SYN_REPORT`/`SYN_DROPPED`
  y el overflow descarta lo nuevo, cuenta `dropped()` y entrega un
  `SYN_DROPPED` sintético. Los valores de `key`/`button`/`rel`/`abs` son el
  espacio de códigos interno (contrato hardware virtio-input/PS2/HID). El
  keymap ASCII/terminal (`ascii`, `terminal_key`, `key_action`, `KeySequence`)
  se movió a `services/src/console/keymap.rs`; este crate no contiene tablas
  US, keymap ni UAPI evdev. Sin estado rel/abs, LEDs, repeat ni ioctls en este
  crate.
- `DrmDevice` separa el contrato neutral del driver: versión/caps, recursos,
  CRTC/encoder/connector, dumb, framebuffers, SETCRTC, page flip y vblank; los
  métodos nuevos tienen default `DrmError::NotSupported` para no romper
  implementaciones antiguas. La uAPI extendida (planos, propiedades, atomic,
  eventos, GEM/PRIME, syncobj), master/auth y sus tests viven en
  `abi-linux/src/dispatch/io/drm/` sobre este modelo.
- `MockDrm` exige pitch alineado a 64, 4096x4096 máximo, presupuesto de dumb
  buffers, handles/fbs acotados, `DisplayFormat::Xrgb8888`/`Argb8888` en
  `ADDFB2` y validación de SETCRTC; devuelve `DrmError` neutral (sin errno; la
  personalidad ABI lo traduce). `Capability::Prime` devuelve `CapValue` sin
  soporte dma-buf; `DumbBuffer` y profundidad preferida se exponen como
  `CapValue`. `destroy_dumb`/`remove_fb` fallan con `Busy` mientras haya
  mappings o scanout. Sin `MOCK_MAGIC`, `set_master`, `get_magic` ni
  `auth_magic` en gfx.
- `InputEvent` es el evento neutral (timestamp, `kind: EventType` semántico,
  código de entrada interno/hardware y valor) sin layout ABI; el
  `struct input_event` de 24 bytes y su serialización viven en
  `abi-linux/src/dispatch/io/input/`. El origen real (virtio-input, USB HID,
  PS/2) emite este evento neutral. `EventQueue` tiene capacidad 256 y almacena
  `EventRecord` con `who`; `read` corta en `SYN_REPORT`/`SYN_DROPPED` y el
  overflow descarta lo nuevo, cuenta `dropped()` y entrega un `SYN_DROPPED`
  sintético. Sin semántica rel/abs, LEDs, timer de repeat ni ioctls evdev; el
  keymap US y el terminal están en `services/src/console/keymap.rs`.
- `Surface` es un `Vec<u32>` de píxeles CPU con `fill_rect`, `blit` opaco,
  `resize` y `copy_to_stride`. `Compositor` posee la surface de pantalla,
  mantiene ventanas de abajo a arriba, damage coalescido y foco; `render` solo
  redibuja rectángulos sucios y devuelve `DamageList`. El backend presenta; el
  crate no toca pantalla.
- `Window` tiene rectángulo exterior, surface de cliente, título, visibilidad y
  `WindowStyle`; el área cliente excluye borde y barra de título. La copia es
  1:1 y opaca (sin alpha, escalado ni blur).
- `Terminal` acota su scrollback (128 por defecto) y su grid; `Editor` mantiene
  líneas y cursor; `Monitor` guarda líneas de contador. Ninguno llama al
  kernel ni lee relojes.
- `font::FONT_8X16` es una tabla `const` de 95 glifos, 16 bytes por glifo, bit 7
  a la izquierda. Deriva de Terminus Regular 8x16 (OFL-1.1); `NOTICE` contiene
  la atribución, el SHA-256 y el texto completo de la licencia.
- `TextGrid` usa celdas estáticas (`MAX_COLS = 512`, `MAX_ROWS = 64`), no
  asigna y conserva el estado del parser ANSI entre escrituras partidas. El
  wrap es diferido y el scroll interno limpia la última fila.
- `ConsoleSurface` define coordenadas de celda; `FbSurface` solo acepta
  `bpp = 4` con `Rgb`/`Bgr`, respeta `stride` y no escribe padding ni filas
  fuera de la banda de scroll.

Integración con `kernel`:

- `kernel` reexporta el crate como `kernel::gfx`.
- El framebuffer real de arranque (GOP) y su mapping viven en `kernel-boot`/
  `kernel`; `kernel-gfx` solo describe geometría y píxeles.
- La consola GOP (`fbcon`) en `kernel` usa `FbSurface::new(&fb, mapped_buffer)`
  y `TextGrid`, alimenta bytes desde el teclado y llama a `render`/`scroll_up`.
- Este crate no contiene driver DRM, char device, VMA, ioctl dispatch ni
  virtio-gpu: el mock define el contrato neutral y el servicio real vive en
  `kernel-services::drm` (backends, lifecycle/VT hooks, números de nodo
  configurables, VMA y registro de `dri/card0`/`dri/renderD128`; conserva como
  residual las rutas de nodo `/dev/dri/...` y el formateo sysfs de
  conectores/DPMS) con el driver virtio-gpu 2D en `kernel-drivers::virtio_gpu`
  y `kernel-services::drm::virtio`; la uAPI Linux, el dispatcher de ioctls y
  master/auth (`master.rs`) viven en `abi-linux`.
- La capa de entrada real (`read`/`poll`, grab, reloj y estado) vive en
  `kernel-services::input` sobre `kernel-drivers::virtio_input`, `i8042` y
  xHCI; su traducción `EVIOC*`/`input_event` y codec viven en `abi-linux`.
- `MAP_DUMB` devuelve un offset que la capa VMA de `repos/services/src/drm/` traduce a
  `MAP_SHARED` RW/NX sobre el buffer DMA del kernel; no se aceptan páginas de
  usuario.
- `lib.rs` declara `#![forbid(unsafe_code)]`; no hay excepciones.

Reglas de dependencia:

- Sin MMIO, PCI, DMA, interrupciones, ioctls ni acceso a hardware.
- Sin drivers reales (virtio-gpu, KMS, GOP mapping); eso va en
  `kernel-drivers`/`kernel`.
- Sin syscalls, procesos, scheduler ni userland.
- Sin Wayland/wlroots, protocolo de ventanas ni libinput.
- Sin crates externos ni dependencias del workspace sin justificación.
- Sin parsing de fuentes en build/runtime ni build scripts para la tabla.
- Sin estado global mutable ni asignación de frames del kernel.

## Tests host y smokes QEMU

Comandos locales:

```bash
source scripts/env.sh
cargo test -p kernel-gfx --offline
cargo clippy -p kernel-gfx --all-targets --offline -- -D warnings
```

Cobertura de host: geometría/offsets/pack_rgb, recorte y unión de rectángulos,
merge/tope de damage, límites/pitch de dumb, map/unmap, fb add/get/remove,
SETCRTC, PAGE_FLIP, recursos, connector, caps y rechazos, layout/key codes,
cola acotada (overflow, lotes SYN, `who`/timestamp) y modifiers, z-order/raise/focus, recorte en bordes, move/resize con damage viejo y
nuevo, merge de damage sin pantalla completa, decoraciones y glifos de título,
scrollback/wrap/cursor del terminal, edición del editor, render del monitor,
determinismo del render y copia a dumb con pitch, cobertura/fallback de la
fuente, controles CR/LF/BS/TAB, wrap/scroll, ANSI con secuencias partidas,
glifos con stride padding y ambos formatos, cursor/erase y scroll de banda sin
tocar bytes fuera.

Los e2e de framebuffer, screenshot e input no viven en este repo:

```bash
cargo xtask screenshot
bash repos/tests/qemu/boot-smoke.sh esp
bash repos/tests/qemu/matrix-smoke.sh
```

| Comprobación | Qué valida | Relación con este crate |
|---|---|---|
| `cargo xtask screenshot` | Consola monocroma con texto por píxeles sobre el framebuffer de QEMU | Valida la ruta de framebuffer del kernel/GOP, no el compositor de `kernel-gfx` |
| `boot-smoke.sh` | Arranque, framebuffer y consola | Comprueba que el framebuffer de arranque está disponible |
| `matrix-smoke.sh` | Matriz completa, incluido screenshot | Orquesta el arranque y la comprobación de píxeles |

Los smokes de compositor, DRM/KMS, texto y entrada viven en `repos/tests`
(aunque el compositor de este crate se valida con `compositor-smoke.py`). No hay
`benches/` ni `examples/` locales; los 91 tests son de host (65 unitarios + 25
integración).

## Límites, deuda y próximos pasos

Límites actuales:

- Este crate no incluye driver DRM real, registro char, ioctl dispatch,
  `copy_from_user`/`to_user`, VMA ni mapping de framebuffer: viven en
  `repos/services/src/drm/`, que registra `card0` y `renderD128` vía hooks con
  números configurables y usa el modelo neutral de este crate junto con la
  uAPI/structs de `abi-linux`; master/auth y lifecycle/VT están en
  `abi-linux/src/dispatch/io/drm/master.rs` y los hooks de servicios.
  `MockDrm` es el contrato probado en host.
- El driver virtio-gpu 2D y la presentación real viven en
  `kernel-drivers::virtio_gpu` y `repos/services/src/drm/virtio.rs`/
  `repos/services/src/virtio_gpu.rs`; en este crate el flip del mock es síncrono, sin
  eventos ni vsync y `WAIT_VBLANK` no duerme.
- Sin GBM, EGL ni drivers reales en este crate; el soporte de atomic/planos/
  propiedades, eventos vblank, PRIME/dma-buf, GEM FLINK/OPEN/CLOSE y
  `renderD128` lo implementa el servicio de `repos/services/src/drm/` y el dispatcher de `abi-linux`. Cursor, flip
  asíncrono, modifiers con tiling, syncobj operativo y leases operativas siguen
  fuera.
- El backend real de entrada vive en `repos/services/src/input/` sobre
  `kernel-drivers::virtio_input`, xHCI y el fallback PS/2 (`repos/services/src/input/`):
  expone `/dev/input/event0` con `read` 24 B, `poll`, `EVIOC*`, grab y reloj, y
  el keymap/routing de consola está en `services/src/console/keymap.rs` y
  `services/src/input/evdev.rs` (que conserva el nombre interno y metadatos
  neutrales de `evdev`). Este crate no incluye keymap, rel/abs, LEDs, timer de
  repeat ni ioctls evdev; libinput no está soportado.
- Sin Wayland/wlroots ni protocolo propio de ventanas.
- Sin Mesa llvmpipe/EGL ni render acelerado.
- `Compositor::render` ya recorta por damage; no hay benchmark del compositor.
- `TextGrid::render` redibuja todo el grid; `FbSurface::scroll_up` ya limita la
  copia a la banda.
- Sin alpha, blend, blur, sombras, shaders, escalado ni rotación; sin cursor de
  puntero, arrastre ni redimensionado interactivo; sin plumbing de entrada ni
  integración DRM dentro del compositor.
- El daño se coalesce a 16 rectángulos; un frame con más regiones puede acabar
  en una unión grande.
- `PixelFormat` se duplica respecto a `kernel-boot` y no se convierte.
- `FbSurface` solo soporta `bpp = 4` y `Rgb`/`Bgr`.
- Fuente fija 8x16; UTF-8 común se translitera a ASCII; sin glyphs anchos, selección de fuente,
  escalado, negrita/cursiva, parpadeo ni estilos SGR.
- ANSI limitado: sin regiones de scroll, alternate screen ni secuencias
  privadas con efecto (OSC/DCS se consumen, SGR se ignora).
- La consola aún no está conectada a `kernel-boot`/`kernel`.
- Sin benchmarks; los objetivos de 60 FPS en 1080p son de diseño, no medidos.

Deuda y próximos pasos (F4):

1. Ampliar la consola GOP (`fbcon` en `kernel`) con colores/SGR y escalado.
2. Damage de texto/celdas y benchmark del compositor.
3. Completar el backend DRM de `repos/services/src/drm/` y `abi-linux/src/dispatch/io/drm/`: cursor, flip asíncrono,
   modifiers con tiling, syncobj operativo y leases; ampliar virtio-gpu más
   allá de 2D.
4. Wayland/wlroots o protocolo propio mínimo en userland; Mesa llvmpipe/EGL.

F3 (9p/virtio-fs, nodos de bloque, virtio-net, ext4 RW, xpm) no toca este
crate; el trabajo gráfico pertenece a F4.

## Documentos relacionados y mantenimiento

- [`../README.md`](../README.md): índice del repositorio y enlaces a `docs/`.
- [`tecnica.md`](tecnica.md): índice de las páginas técnicas y regla de lectura.
- Páginas técnicas: [`01`](tecnica/01-modelo-framebuffer.md),
  [`02`](tecnica/02-drm-kms-uapi.md), [`03`](tecnica/03-input-evdev.md),
  [`04`](tecnica/04-compositor-damage.md), [`05`](tecnica/05-texto-fuente-fb.md)
  y [`06`](tecnica/06-rendimiento-tests-limites.md).
- [`estructura.md`](estructura.md): árbol, módulos y reglas de dependencia.
- En el workspace, `repos/tests/qemu/README.md` y el `xtask` documentan
  el arranque, el screenshot y sus requisitos.

Al cambiar este repo:

1. Si añades un módulo, actualiza el mapa de módulos de este índice y el de
   `estructura.md`.
2. Si añades tests, actualiza el recuento y la columna de verificación; el
   número vigente se obtiene de los `#[test]` de `src/` y `tests/`.
3. Si cambias la fuente, actualiza `NOTICE` (atribución, SHA-256 y OFL) y
   [`tecnica/05-texto-fuente-fb.md`](tecnica/05-texto-fuente-fb.md) §9.1.
4. Si añades un backend o un smoke, documenta dónde vive la implementación y
   enlaza el script; no lo presentes como parte de este crate.
5. Mantén `compositor` sin dependencias de `drm` y `text` sin dependencias de
   `fb_surface`; el backend presenta el buffer y el damage. Los widgets del
   compositor usan la fuente embebida, no `fb_surface`.
6. No dupliques el diseño de `tecnica/`; enlaza la página y la sección concretas
   y verifica los enlaces a `../src/`.

Licencia: doble GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor. La tabla de fuente
Terminus es OFL-1.1; ver `../NOTICE`.
