# Módulos

Detalle canónico: [`tecnica/01-modelo-framebuffer.md`](tecnica/01-modelo-framebuffer.md)
§3 y [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6, y
[`estructura.md`](estructura.md).

| Módulo | Responsabilidad |
|---|---|
| `framebuffer` | geometría GOP, `put_pixel`/`clear` con bounds, `PixelFormat::pack_rgb` |
| `font` | tabla `const` Terminus 8x16 ASCII 0x20..=0x7E y glifo de respaldo |
| `text` | `TextGrid` sin alloc, controles CR/LF/BS/TAB, wrap, scroll, ANSI y `ConsoleSurface` |
| `fb_surface` | `FbSurface`: blitting de glifos, cursor y scroll de banda sobre `Framebuffer` |
| `rect` | intersección/unión/contains |
| `damage` | coalescencia de rectángulos sucios |
| `drm` | modelo neutral DRM/KMS (`DisplayMode`, `DisplayFormat`, `DumbBuffer`, `PlaneRequest`, `PageFlip`, `BlobData`, `DrmEvent`, `Capability`, `DrmError`), trait `DrmDevice` y `MockDrm` con scanout de dumb buffers (sin master/auth ni `MOCK_MAGIC`); la uAPI/ioctls Linux y `master.rs` viven en `abi-linux/src/dispatch/io/drm/` |
| `input` | `InputEvent` neutral (sin layout Linux), `EventType` semántico, códigos internos hardware, modifiers y `EventQueue` de 256; sin keymap ASCII/terminal (vive en `services/src/console/keymap.rs`) ni UAPI evdev (vive en `abi-linux/src/dispatch/io/input/`) |
| `compositor` | `Surface`, `Window` decorada y `Compositor` z-order con damage; `Terminal`, `Editor`, `Monitor` y `draw_text` |

`drm` se organiza en `src/drm.rs` (trait y reexports), `src/drm/model/`
(`types`, `mode`, `framebuffer` neutrales) y `src/drm/mock.rs` +
`src/drm/mock/device.rs` (dispositivo mock). La uAPI Linux se movió a
`abi-linux/src/dispatch/io/drm/` (`uapi.rs`, `ioctl_numbers.rs`, `convert.rs`,
`gem/kms/props/atomic/syncobj/wire/user.rs`).
