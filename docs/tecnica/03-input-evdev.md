# 7. Entrada

> **Actualización 2026-12-30:** `kernel-gfx::input` expone el modelo neutral
> (`EventType` semántico, `InputEvent` sin layout Linux, códigos internos
> hardware, `EventQueue` y `Modifiers`); el keymap ASCII/terminal (`ascii`,
> `terminal_key`, `key_action`, `KeySequence`) se movió a
> `repos/services/src/console/keymap.rs` y la uAPI evdev Linux
> (`struct input_event` de 24 B, `EVIOC*`, `EV_*`, `SYN_*`, `KEY_*`, codecs y
> conversiones) vive en `repos/abi-linux/src/dispatch/io/input/`. El servicio
> neutral (`InputDeviceOps`/`InputEventCodec`/`InputIoctlHook`) está en
> `repos/services/src/input/`; los drivers HID/virtio/PS2 emiten
> `InputEvent` neutral.

Parte de la [documentación técnica](../tecnica.md) de kernel-gfx.

## 7.1 Tipos evdev

- `InputEvent` es un evento neutral (timestamp, `kind: EventType`, código de
  entrada interno/hardware y valor) sin layout ABI; el `struct input_event` de
  24 B y su serialización viven en `abi-linux/src/dispatch/io/input/`.
- `EventType`: `Syn`, `Key`, `Rel`, `Abs`, `Msc`, `Sw`, `Led` (tipo semántico;
  la traducción a `EV_*` Linux se hace en `abi-linux`).
- `key::*` es un subconjunto de códigos internos hardware (contrato
  virtio-input/PS2/HID; las tablas HID→Linux evdev viven en
  `abi-linux/src/dispatch/io/input/`); no están todos.
- `Modifiers` es un bitset (`SHIFT`, `CTRL`, `ALT`, `CAPS`) con `contains` y
  `union`. `modifier_for_key` mapea los códigos de Shift/Ctrl/Alt/Caps.
- `syn` y `key_state` fijan `SYN_REPORT`/`SYN_DROPPED` y
  `RELEASE`/`PRESS`/`REPEAT` sin números mágicos.

## 7.2 Cola acotada (`EventQueue`)

`EventQueue` tiene capacidad fija `EVENT_QUEUE_CAPACITY = 256` (sin `alloc`) y
almacena `EventRecord { who: u32, event: InputEvent }`. El campo `who` es el
identificador de la fuente (por ejemplo el índice del dispositivo) y se inyecta
con `EventQueue::with_who`, `set_who` o `push_with_who`; la marca de tiempo se
inyecta con `set_now` + `push_now`, `push_at(sec, usec, event)` o se conserva la
del `InputEvent`. Los tests de host usan esa inyección para comprobar que
`who`/timestamp sobreviven al `push`/`pop`.

Semántica:

- `push` encola y actualiza los modifiers en el mismo orden en que llegan los
  eventos; un `SYN_REPORT` cierra el lote (`batches()`).
- `pop` devuelve un registro.
- `read(&mut [EventRecord])` devuelve un lote completo: se detiene tras
  `SYN_REPORT`, tras `SYN_DROPPED` o al llenar el buffer. Si no hay `SYN`, los
  eventos disponibles se devuelven como lote parcial (`batch_complete = false`)
  y `pending_batch()` indica que no se cerró.
- Política de overflow: al llenarse la cola se descartan los eventos nuevos,
  `dropped()` los cuenta y el primer `pop`/`read` posterior entrega un
  `EV_SYN`/`SYN_DROPPED` sintético (con `who` y el reloj inyectado) antes de los
  registros antiguos, como exige el contrato evdev; los modifiers se limpian
  porque el estado ya no es fiable. Un `SYN_DROPPED` real también corta el
  `read`.
- Los modificadores se actualizan en `push`: Shift/Ctrl/Alt se activan con
  `PRESS` y se liberan con `RELEASE`; Caps Lock conmuta con `PRESS`; `REPEAT`
  no cambia el estado.

## 7.3 Keymap de consola (fuera de kernel-gfx)

`ascii`, `terminal_key`, `key_action` y `KeySequence` se movieron a
`repos/services/src/console/keymap.rs`; `kernel-gfx::input` ya no exporta esas
funciones ni tablas US. En `services`, `ascii(code, modifiers)` mapea un teclado
US a un byte (letras con Shift/Caps, dígitos y símbolos con Shift, espacio,
CR para Enter/Enter numérico, DEL para Backspace, Tab y Escape), `terminal_key`
emite secuencias xterm para flechas/edición/F1-F12 y bytes de control con Ctrl,
y `key_action` traduce acciones de shell. `services/src/input/evdev.rs` conecta
el evento neutral con ese keymap para la consola; Ctrl/Alt no se consumen aquí:
el shell decide atajos.

## 7.4 Límites

- No hay semántica de dispositivos relativos/absolutos: `Rel`/`Abs` se pueden
  encolar, pero el compositor no mueve cursor ni procesa ejes.
- No hay LEDs (`EV_LED`), estado de locks ni cola de salida.
- No hay temporizadores de repetición: el driver solo transporta `REPEAT` si la
  feature `VIRTIO_INPUT_F_REPEAT` se negoció; el timer, si existe, es del
  kernel/userland.
- No hay capa evdev (`file_operations`, `unlocked_ioctl`, `poll_wait`,
  `copy_to_user`): este crate solo define eventos, códigos hardware, modifiers y
  la cola; el keymap/routing de consola está en
  `services/src/console/keymap.rs`/`services/src/input/evdev.rs`.

## 7.5 Glue exacto en el kernel

El backend real vive fuera de `kernel-gfx`; el contrato mínimo es:

1. Registrar el dispositivo de entrada y crear `/dev/input/event0` (char
   major 13, minor 64; el input core de Linux lo crea al registrar).
2. `read(fd, buf, 24)` devuelve `struct input_event` de 24 B (este
   `InputEvent`), con tantos registros como quepan; `poll(fd, POLLIN)` despierta
   cuando hay un lote y `O_NONBLOCK` devuelve `EAGAIN` si no hay datos.
3. `ioctl` tipados: `EVIOCGNAME(256)` = `0x81004506` copia el nombre
   NUL-terminado, `EVIOCGBIT(0, 4)` = `0x80044520` devuelve los tipos soportados
   y `EVIOCGBIT(EV_KEY, 96)` = `0x80604521` el bitmap de teclas. La fórmula es
   `_IOC(_IOC_READ, 'E', nr, len)` con `nr = 0x06` para `EVIOCGNAME` y
   `nr = 0x20 + ev` para `EVIOCGBIT`; el glue debe validar `len`, copiar con
   `copy_to_user` y devolver `EINVAL`/`ENOTTY` como corresponda.
4. El driver virtio-input (`kernel-drivers::virtio_input`) entrega eventos por
   `EventSink`; el adaptador del kernel envuelve esta `EventQueue` en un newtype
   (las reglas de orphan impiden implementar el trait foráneo directamente),
   llama a `set_who` con el índice del dispositivo y a `set_now` con el reloj
   del kernel, y hace `push` de cada evento decodificado. El routing a consola
   usa el keymap de `services/src/console/keymap.rs`.

virtio-input y USB HID producen estos eventos; el backend real no está en este
crate y libinput es userland. El protocolo virtio-input, la negociación y el
polling viven en `kernel-drivers::virtio_input`.
