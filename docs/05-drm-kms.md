# DRM/KMS uAPI mínima (F4.1 M3)

Detalle canónico: [`tecnica/02-drm-kms-uapi.md`](tecnica/02-drm-kms-uapi.md) §6.

> **Actualización 2026-12-30:** la uAPI Linux DRM/KMS (números `_IOC`
> `DRM_IOCTL_*`, structs `drm_*`, `DRM_FORMAT/MODE/CAP/EVENT/SYNCOBJ`, codecs
> y conversiones) y el master/auth (`master.rs`) se movieron a
> `repos/abi-linux/src/dispatch/io/drm/`. Este crate (`kernel-gfx`, 91 tests =
> 65 unit + 26 integración) conserva el modelo neutral (`DisplayMode`,
> `DisplayFormat`, `DumbBuffer`, `PlaneRequest`, `PageFlip`, `BlobData`,
> `DrmEvent`, `Capability`, `DrmDevice`, `MockDrm`, `DrmError` sin errno).
> `DrmDevice`/`MockDrm` no tienen métodos de master/auth ni `MOCK_MAGIC`; los
> números de nodo son configurables desde `abi-linux` y las menciones a la uAPI
> de este documento describen el contrato que implementa `abi-linux` sobre el
> modelo neutral.

La uAPI se define para x86_64 Linux: números `_IOC` con dirección, tipo `'d'`,
número y tamaño, más structs `repr(C)` con tests de `size_of`/`offset_of!`.
Los punteros de usuario se modelan como `u64`; ni `kernel-gfx` ni el modelo
neutral los dereferencian.

| Grupo | ioctls | Estado |
|---|---|---|
| Identidad | `VERSION`, `GET_CAP`, `GET_MAGIC`, `AUTH_MAGIC`, `SET_MASTER`, `DROP_MASTER` | Implementado en `abi-linux`; master/auth en `dispatch/io/drm/master.rs` (propiedad por backend/archivo, inicio del primer opener primario, render nodes nunca master, revocación por VT hook); no en `kernel-gfx` |
| Recursos | `MODE_GETRESOURCES`, `MODE_GETCRTC`, `MODE_GETENCODER`, `MODE_GETCONNECTOR` | Implementado con arrays de dos llamadas |
| Framebuffers | `MODE_GETFB`, `MODE_ADDFB`, `MODE_GETFB2`, `MODE_ADDFB2`, `MODE_RMFB`, `MODE_CLOSEFB` | Solo XRGB8888/ARGB8888 de 32 bpp |
| Dumb | `MODE_CREATE_DUMB`, `MODE_MAP_DUMB`, `MODE_DESTROY_DUMB` | Pitch alineado a 64; 4096x4096 máximo |
| Presentación | `MODE_SETCRTC`, `MODE_PAGE_FLIP`, `WAIT_VBLANK`, `CRTC_GET_SEQUENCE` | SETCRTC validado; flip síncrono; vblank y secuencia inmediatos |

Límites del dispositivo mock:

- Tamaño máximo 4096x4096 y pitch máximo 16384 bytes (4096 píxeles x 4).
- Pitch calculado como `align_up(width * 4, 64)`.
- Presupuesto total de dumb buffers de 64 MiB, 64 handles y 64 framebuffers.
- Formato único `DRM_FORMAT_XRGB8888`; `ADDFB` legacy acepta `bpp = 32` y
  `depth = 24` o `32`.
- `SETCRTC` exige CRTC/connector/fb existentes, modo del connector, `x = y = 0`
  y dimensiones del fb iguales al modo. `fb_id = 0` desactiva el CRTC.
- `PAGE_FLIP` solo acepta `flags = 0` y CRTC activo; no hay eventos de flip.
- `WAIT_VBLANK` devuelve de inmediato la secuencia actual y no duerme.
- Los handles empiezan en 1, son opacos y se validan en cada operación.

Los errores tipados `DrmError` se corresponden con errno: `EINVAL` (22),
`ENOENT` (2), `ENOSPC` (28), `ENOMEM` (12), `EBUSY` (16) y `ENOTTY` (25).
`DESTROY_DUMB` devuelve `EBUSY` si el handle está mapeado o en un fb;
`RMFB` devuelve `EBUSY` si el fb está en scanout.

`MockDrm` mantiene una tabla de handles, una tabla de framebuffers, el estado de
scanout, un contador `page_flip_fence`, una secuencia de vblank y un modo
1024x768@60 con un CRTC, un encoder y un connector virtual. Expone helpers de
host (`dumb_bytes`, `map_count`, `unmap_dumb`) que no forman parte de la uAPI y
no implementa master/auth ni `is_master`/`MOCK_MAGIC`.

## Rutas libdrm habilitadas

El subconjunto cubre el camino de scanout con dumb buffers usado por clientes
sencillos tipo `kmscube`/`modedb` (`modetest`) en su primera configuración:

1. `drmGetVersion`, `drmGetCap` y `drmSetMaster`/`drmDropMaster`.
2. `drmModeGetResources`, `drmModeGetConnector` y la elección de modo.
3. `drmModeCreateDumbBuffer`, `drmModeMapDumbBuffer` y el `mmap` del offset.
4. `drmModeAddFB` (legacy) o `drmModeAddFB2` con XRGB8888.
5. `drmModeSetCrtc` para activar el modo.
6. `drmModePageFlip` síncrono (sin `DRM_MODE_PAGE_FLIP_EVENT`).
7. `drmModeRmFB` y `drmModeDestroyDumbBuffer` al cerrar.

Lo que **no** cubre este crate (parte del glue de `kernel` ya lo implementa):

- GBM, EGL y Mesa; el render node (`renderD128`) y PRIME/dma-buf con fds reales
  los implementa el servicio de `repos/services/src/drm/` con la uAPI de
  `abi-linux` (`DRM_CAP_PRIME=IMPORT|EXPORT`).
- Cursor, page-flip asíncrono, modifiers con tiling, leases operativas y
  syncobj operativo; la uAPI declara el vocabulario de sincronización pero el
  backend de `kernel` aún no lo hace operativo.
- En el mock, `PAGE_FLIP` es síncrono y sin evento; el glue de `kernel`
  implementa `PAGE_FLIP` con eventos `drm_event_vblank` y `CRTC_GET_SEQUENCE`.
- Modos entrelazados, YUV, formatos exóticos o múltiples planos.
- `GEM_CLOSE`/`GEM_FLINK`/`GEM_OPEN`, PRIME, planos/propiedades y `MODE_ATOMIC`
  tienen números/structs en `abi-linux/src/dispatch/io/drm/` y están
  implementados sobre el modelo neutral (`kernel-gfx`) y `repos/services/src/
  drm/`; el mock de host sigue siendo el contrato mínimo de dumb scanout.

Por tanto, el camino libdrm de `kmscube`/`modedb` para dumb buffers,
`AddFB`/`AddFB2`, `SetCrtc` y flip está cubierto por el glue de `kernel`; su
bucle de page flip con evento usa los eventos vblank del kernel.

## Integración actual con `/dev/dri/card0` y `renderD128`

El crate es puro; el glue implementado vive en `repos/services/src/drm/` (con
hooks neutrales `DrmIoctlHook`/`DrmEventCodec`, lifecycle/VT y números de nodo
configurables), la uAPI y master/auth en `abi-linux/src/dispatch/io/drm/`
(`master.rs`) y el driver virtio-gpu 2D en `kernel-drivers::virtio_gpu` +
`repos/services/src/drm/virtio.rs` (`repos/services/src/virtio_gpu.rs`).
`abi-linux/src/dispatch/io.rs::install_device_policy()` instala los números
Linux `226/0/128` (el servicio parte de números neutrales `0:0`):

1. Registra `card0` y el render node `renderD128` con los números configurados
   (`226:0` y `226:128` en Linux) y permisos en `repos/services/src/drm/`;
   `master.rs` aplica semántica master/auth (el primer opener primario puede
   ser master; el render node nunca; `open`/`close` y VT-switch llegan por
   hooks neutrales). El backend es memoria/virtio-gpu y mantiene fallback
   simpledrm GOP cuando no hay virtio-gpu.
2. Despacha ioctls en `abi-linux/src/dispatch/io/drm/` comprobando los
   números uAPI y traduciendo al modelo neutral `DrmDevice`/`DrmIoctlHook`; un
   request desconocido o no soportado se responde con `DrmError::NotSupported`
   (`ENOTTY` en `abi-linux`).
3. Hace `copy_from_user` del struct `repr(C)` completo, valida tamaños y
   punteros, lo convierte a los tipos de alto nivel y llama al `DrmDevice`
   (backend de memoria o virtio-gpu).
4. Copia las salidas con `copy_to_user`; `GETRESOURCES`/`GETCONNECTOR` usan el
   patrón de dos llamadas: primero counts con arrays nulos, después arrays del
   usuario con capacidad y counts reales.
5. Implementa `MAP_DUMB` como búsqueda del handle y creación de una VMA
   `MAP_SHARED`, RW y NX sobre el buffer DMA del kernel, nunca sobre páginas de
   usuario arbitrarias. En x86/QEMU la coherencia es de hardware;
   `sync_for_device`/`sync_for_cpu` quedan como no-op y punto de extensión.
6. Actualiza el scanout en `SETCRTC`/`PAGE_FLIP`, emite eventos vblank
   (`drm_event_vblank`) y expone `CRTC_GET_SEQUENCE`; el flip del mock sigue
   siendo síncrono.
7. Aplica la comprobación de root/`CAP_SYS_ADMIN` para `SET_MASTER` en
   `abi-linux` (`master.rs`/dispatcher) y separa permisos de card0 y
   renderD128.
8. Mantiene el fallback: si no hay virtio-gpu ni GOP disponible, no se publica
   `card0` y la consola de arranque sigue siendo la salida.

## Extensiones de escritorio (2026-12-19)

La uAPI pura incorpora los bloques que necesita una sesión Wayland genérica:

- **Presupuesto dumb:** `DRM_MAX_DUMB_BYTES` sube a 256 MiB por dispositivo
  para dar cabida a doble buffer 4K; el límite geométrico sigue en 4096x4096.
- **Syncobj:** structs `DrmSyncobjCreate/Destroy/Handle/Transfer/Wait/
  TimelineWait/Eventfd/Array/TimelineArray` y números de ioctl
  `SYNCOBJ_{CREATE,DESTROY,HANDLE_TO_FD,FD_TO_HANDLE,WAIT,RESET,SIGNAL,
  TIMELINE_WAIT,QUERY,TRANSFER,TIMELINE_SIGNAL,EVENTFD}` con tamaños x86_64
  comprobados mediante `size_of`/`offset_of!`.
- **Evento de secuencia:** `DrmEventCrtcSequence` (32 B) y
  `CRTC_QUEUE_SEQUENCE` completan el vocabulario de vblank/secuencia.
- **Formatos/EDID:** `DRM_FORMAT_MOD_LINEAR`, conectores `UNKNOWN`,
  `DISPLAYPORT`, `HDMIA` y `eDP` además de `VIRTUAL`.
- **Gamma legacy:** `DrmModeCrtcLut` (32 B) con ioctls
  `MODE_GETGAMMA` (0xA4) y `MODE_SETGAMMA` (0xA5).

Las extensiones son genéricas: no incluyen políticas de compositor ni
constantes específicas de un escritorio.
