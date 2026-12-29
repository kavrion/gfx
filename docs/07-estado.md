# Estado

Detalle canónico: [`README.md`](README.md) (portal y estado) y
[`tecnica/06-rendimiento-tests-limites.md`](tecnica/06-rendimiento-tests-limites.md) §11.

F4.0 (texto): renderizador de texto puro implementado y testeado en host.
F4.1 M3 (DRM/KMS): modelo neutral (`DisplayMode`, `DisplayFormat`,
`DumbBuffer`, `PlaneRequest`, `PageFlip`, `BlobData`, `DrmEvent`, `Capability`,
`DrmDevice`, `MockDrm`) implementado y testeado en host. F4.2 core (entrada):
`EventType` semántico, `InputEvent` neutral sin layout Linux, cola acotada,
batching por `SYN_REPORT`, modifiers y tests de host; el keymap ASCII/terminal
vive en `repos/services/src/console/keymap.rs`. F4.3 core
(compositor): ventanas decoradas con z-order, damage parcial, `Terminal`,
`Editor`, `Monitor`, `draw_text` y copia al dumb buffer probados en host.
Total (2026-12-29): **59 tests unitarios + 25 de integración = 84 tests**. La
uAPI Linux (`DRM_IOCTL_*`, structs `drm_*`, `input_event` 24 B, `EVIOC*`,
`EV_*`, codecs) vive en `repos/abi-linux/src/dispatch/io/{drm,input}/`.
Es un crate puro, sin I/O ni aceleración.

Implementado:

- `Framebuffer` con `is_valid`, `required_size`, `pixel_offset`, `put_pixel`
  para 3/4 bytes por píxel y `clear`; `PixelFormat::pack_rgb` para Rgb/Bgr;
- `font`: Terminus Regular 8x16 para ASCII 0x20..=0x7E, tabla `const` extraída
  una vez (sin build script ni parsing en runtime) y fallback `?`;
- `TextGrid`: celdas estáticas, CR/LF/BS/TAB, wrap diferido, scroll, cursor y
  subconjunto ANSI con estado de parser persistente;
- `ConsoleSurface` y `FbSurface`: blitting de glifos con palabras fg/bg,
  subrayado de cursor, borrado de celda y scroll de banda stride-aware;
- `Rect` con `intersect`, `union`, `contains` y `area`;
- `DamageTracker`/`DamageList` con merge de intersecciones y tope de 16
  rectángulos;
- `drm`: modelo neutral (`DisplayMode`, `DisplayFormat`, `DumbBuffer`,
  `PlaneRequest`, `PageFlip`, `BlobData`, `DrmEvent`, `Capability`, `DrmError`),
  `DrmDevice` y `MockDrm` con pitch a 64, tablas de handles/fbs, SETCRTC, flip
  síncrono, `ADDFB2` XRGB8888/ARGB8888 y valores `CapValue`; la uAPI Linux
  (`DRM_IOCTL_*`, `drm_*`, `DRM_FORMAT/MODE/CAP/EVENT/SYNCOBJ`) y sus codecs
  viven en `abi-linux/src/dispatch/io/drm/`;
- `InputEvent` neutral, `EventType`, subconjunto de key codes y `Modifiers`;
  la uAPI evdev (`input_event`, `EVIOC*`, `EV_*`) en
  `abi-linux/src/dispatch/io/input/`;
- `EventQueue` acotada (256), `EventRecord` con `who`, `push`/`pop`/`read` por
  lotes, overflow con `SYN_DROPPED` sintético y tracking de Shift/Ctrl/Alt/Caps;
- Keymap ASCII/terminal: `ascii`, `terminal_key` y `key_action` ya no viven en
  `kernel-gfx`; se movieron a `repos/services/src/console/keymap.rs` (con sus
  tests) y mapean un teclado US a bytes, CR/DEL/TAB/ESC, control con Ctrl y
  secuencias xterm para flechas, Home/End, PgUp/PgDn, Insert/Delete, Backtab y
  F1-F12. `kernel-gfx::input` conserva eventos, códigos hardware, modifiers y
  la cola `EventQueue`;
- `Compositor` con `Surface` de pantalla, ventanas decoradas, z-order,
  raise/focus/visibilidad, move/resize, damage por ventana y por pantalla y
  `render` que solo redibuja rectángulos sucios;
- `WindowStyle` (borde de 1 px y barra de título de 16 px) con resaltado de
  foco, `client_rect` y surfaces de cliente redimensionables;
- `draw_text`/`draw_text_unwrapped` con fg/bg, wrap y recorte;
- `Terminal` con scrollback acotado, CR/LF/BS/TAB, wrap, cursor y prompt;
- `Editor` multilínea con inserción, borrado, newline y cursores;
- `Monitor` de líneas de contador y `copy_screen_to` con stride para el dumb.

Placeholders o pendiente en este crate (el glue real vive en
`kernel-services`/`abi-linux`):

- glue de consola en `kernel-boot`/`kernel`/`services`: el `fbcon` ya usa
  `TextGrid` y `FbSurface`; falta ampliar colores/SGR y escalado en este crate;
- driver DRM real (`card0`/`renderD128`), ioctl dispatch, copias de usuario y
  VMA: servicios en `repos/services/src/drm/` con hooks `DrmIoctlHook`/
  `DrmEventCodec`, uAPI/dispatch en `abi-linux/src/dispatch/io/drm/` y driver
  virtio-gpu 2D en `kernel-drivers::virtio_gpu`;
- eventos de page flip/vblank: el servicio usa `DrmEvent` neutral y el codec
  `DrmEventCodec` instalado desde `abi-linux`;
- backend real de entrada (virtio-input/USB HID/PS2): drivers emiten
  `kernel_gfx::input::InputEvent` neutral; servicio neutral en
  `repos/services/src/input/` (`InputDeviceOps`/`InputEventCodec`) y uAPI
  evdev en `abi-linux/src/dispatch/io/input/`; libinput (userland) sigue fuera;
- Wayland/wlroots o protocolo propio;
- render con Mesa llvmpipe (depende del kernel/userland, no de este crate).

Límites de entrada (F4.2 core): este crate solo aporta `InputEvent` neutral,
`EventType` semántico, `EventQueue` y modifiers; no hay keymap ASCII/terminal
(aquí), ni semántica rel/abs, LEDs ni timer de repetición. El keymap/routing de
consola está en `services/src/console/keymap.rs` y `services/src/input/evdev.rs`
(que conserva el nombre interno/metadatos neutrales de `evdev`); la uAPI evdev
(`input_event` 24 B, `EVIOC*`, `EV_*`, grab, reloj, reenvío) y su codec viven
en `abi-linux`; el servicio neutral en `repos/services/src/input/` y se
documenta en `repos/kernel/docs/tecnica/11-input-evdev.md`.

`Compositor::render` limpia solo los rectángulos dañados y repinta las ventanas
recortadas a cada uno; el backend recibe esa lista y decide qué copiar. El
`compose(&mut [u32])` heredado sigue copiando la pantalla completa al slice.
`TextGrid::render` redibuja todo el grid; el scroll de banda de `FbSurface` ya
evita reescribir la pantalla completa. No hay alpha, escalado, cursor de
puntero ni vsync; el compositor no lee entrada ni presenta.

## Extensiones de escritorio (2026-12-19; uAPI movida el 2026-12-29)

- La uAPI de syncobj binario/timeline, eventos de secuencia, formatos/EDID y
  gamma (antes `uapi/extended.rs`/`drm/ioctl.rs`) vive ahora en
  `repos/abi-linux/src/dispatch/io/drm/` con sus tests de tamaños/offsets y
  `_IOC`; este crate mantiene los modelos neutrales (`DisplayFormat`,
  `DrmEvent`, `PlaneRequest`, `BlobData`, `Capability`, etc.) y `MockDrm`.
- El resto del comportamiento (planes cursor, LUT gamma, EDID, IN_FORMATS,
  syncobj, DPMS, VT-switch, backend GOP) vive en `repos/services/src/drm/` y
  `abi-linux/src/dispatch/io/drm/`; master/auth (`master.rs`) y la uAPI están en
  `abi-linux`; el servicio conserva como residual las rutas de nodo
  `dri/card0`/`dri/renderD128` y el formateo sysfs de conectores/DPMS. Se
  documenta en `repos/kernel/docs/tecnica/06-virtio/05-gpu.md`.
