//! Neutral input events, input code tables, a bounded event queue and key
//! helpers.
//!
//! The key, button, relative and absolute code values declared here form
//! Kavrion's internal input code space. The values match the hardware
//! protocols consumed by the kernel input drivers (virtio-input, PS/2 and
//! HID/xHCI report the same numeric codes) and are therefore treated as a
//! neutral hardware contract; Linux-specific event layouts, ioctl numbers and
//! `EV_*`/`KEY_*` UAPI constants live in the `abi-linux` personality, which
//! translates between this code space and Linux userspace.

/// Neutral input event kind.
///
/// `as_u16`/`from_u16` translate the kind to and from the internal input code
/// space (the hardware protocol event-type selector). Key and button events
/// share the same internal type selector; they differ in their code range
/// (`button::BASE` and above are buttons).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EventType {
    #[default]
    Syn,
    Key,
    Button,
    Rel,
    Abs,
    Msc,
    Sw,
    Led,
    Snd,
    Rep,
    Ff,
    /// Unknown hardware event type, preserved for diagnostics.
    Other(u16),
}

/// First button/pointer code in the internal input code space.
pub const BUTTON_CODE_BASE: u16 = 0x100;

impl EventType {
    /// Decode a raw hardware event type (without a code).
    pub const fn from_u16(value: u16) -> Option<Self> {
        match value {
            0 => Some(Self::Syn),
            1 => Some(Self::Key),
            2 => Some(Self::Rel),
            3 => Some(Self::Abs),
            4 => Some(Self::Msc),
            5 => Some(Self::Sw),
            17 => Some(Self::Led),
            18 => Some(Self::Snd),
            20 => Some(Self::Rep),
            21 => Some(Self::Ff),
            _ => None,
        }
    }

    /// Decode a raw hardware event type and code into a neutral kind.
    pub const fn from_raw(type_: u16, code: u16) -> Self {
        if let Some(kind) = Self::from_u16(type_) {
            if matches!(kind, Self::Key) && code >= BUTTON_CODE_BASE {
                return Self::Button;
            }
            return kind;
        }
        Self::Other(type_)
    }

    /// Encode the kind into the internal hardware type selector.
    pub const fn as_u16(self) -> u16 {
        match self {
            Self::Syn => 0,
            Self::Key | Self::Button => 1,
            Self::Rel => 2,
            Self::Abs => 3,
            Self::Msc => 4,
            Self::Sw => 5,
            Self::Led => 17,
            Self::Snd => 18,
            Self::Rep => 20,
            Self::Ff => 21,
            Self::Other(value) => value,
        }
    }
}

/// Synchronization event codes (`SYN_*` in the internal code space).
pub mod syn {
    pub const SYN_REPORT: u16 = 0;
    pub const SYN_CONFIG: u16 = 1;
    pub const SYN_MT_REPORT: u16 = 2;
    pub const SYN_DROPPED: u16 = 3;
}

/// Key/button state values carried in [`InputEvent::value`].
pub mod key_state {
    pub const RELEASE: i32 = 0;
    pub const PRESS: i32 = 1;
    pub const REPEAT: i32 = 2;
}

/// Neutral input event.
///
/// Timestamps are stored as seconds/microseconds in the input queue; the ABI
/// personality renders them in the Linux `input_event` layout. This type has
/// no external ABI layout of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputEvent {
    pub sec: i64,
    pub usec: i64,
    pub kind: EventType,
    pub code: u16,
    pub value: i32,
}

impl InputEvent {
    pub const EMPTY: Self = Self {
        sec: 0,
        usec: 0,
        kind: EventType::Syn,
        code: 0,
        value: 0,
    };

    pub const fn new(kind: EventType, code: u16, value: i32) -> Self {
        Self {
            sec: 0,
            usec: 0,
            kind,
            code,
            value,
        }
    }

    /// Build an event from an untrusted/raw hardware event type.
    pub const fn raw(type_: u16, code: u16, value: i32) -> Self {
        Self {
            sec: 0,
            usec: 0,
            kind: EventType::from_raw(type_, code),
            code,
            value,
        }
    }

    /// Replace the timestamp while preserving kind/code/value.
    pub const fn stamped(mut self, sec: i64, usec: i64) -> Self {
        self.sec = sec;
        self.usec = usec;
        self
    }

    pub fn is(&self, kind: EventType, code: u16) -> bool {
        self.kind == kind && self.code == code
    }
}

/// Keyboard key codes in the internal input code space.
pub mod key {
    pub const ESC: u16 = 1;
    pub const DIGIT_1: u16 = 2;
    pub const DIGIT_9: u16 = 10;
    pub const DIGIT_0: u16 = 11;
    pub const MINUS: u16 = 12;
    pub const EQUAL: u16 = 13;
    pub const BACKSPACE: u16 = 14;
    pub const TAB: u16 = 15;
    pub const Q: u16 = 16;
    pub const W: u16 = 17;
    pub const E: u16 = 18;
    pub const R: u16 = 19;
    pub const T: u16 = 20;
    pub const Y: u16 = 21;
    pub const U: u16 = 22;
    pub const I: u16 = 23;
    pub const O: u16 = 24;
    pub const P: u16 = 25;
    pub const LEFT_BRACKET: u16 = 26;
    pub const RIGHT_BRACKET: u16 = 27;
    pub const ENTER: u16 = 28;
    pub const CTRL_LEFT: u16 = 29;
    pub const A: u16 = 30;
    pub const S: u16 = 31;
    pub const D: u16 = 32;
    pub const F: u16 = 33;
    pub const G: u16 = 34;
    pub const H: u16 = 35;
    pub const J: u16 = 36;
    pub const K: u16 = 37;
    pub const L: u16 = 38;
    pub const SEMICOLON: u16 = 39;
    pub const APOSTROPHE: u16 = 40;
    pub const GRAVE: u16 = 41;
    pub const SHIFT_LEFT: u16 = 42;
    pub const BACKSLASH: u16 = 43;
    pub const Z: u16 = 44;
    pub const X: u16 = 45;
    pub const C: u16 = 46;
    pub const V: u16 = 47;
    pub const B: u16 = 48;
    pub const N: u16 = 49;
    pub const M: u16 = 50;
    pub const COMMA: u16 = 51;
    pub const DOT: u16 = 52;
    pub const SLASH: u16 = 53;
    pub const SHIFT_RIGHT: u16 = 54;
    pub const KP_MULTIPLY: u16 = 55;
    pub const ALT_LEFT: u16 = 56;
    pub const SPACE: u16 = 57;
    pub const CAPS_LOCK: u16 = 58;
    pub const F1: u16 = 59;
    pub const F2: u16 = 60;
    pub const F3: u16 = 61;
    pub const F4: u16 = 62;
    pub const F5: u16 = 63;
    pub const F6: u16 = 64;
    pub const F7: u16 = 65;
    pub const F8: u16 = 66;
    pub const F9: u16 = 67;
    pub const F10: u16 = 68;
    pub const NUM_LOCK: u16 = 69;
    pub const SCROLL_LOCK: u16 = 70;
    pub const KP_7: u16 = 71;
    pub const KP_8: u16 = 72;
    pub const KP_9: u16 = 73;
    pub const KP_MINUS: u16 = 74;
    pub const KP_4: u16 = 75;
    pub const KP_5: u16 = 76;
    pub const KP_6: u16 = 77;
    pub const KP_PLUS: u16 = 78;
    pub const KP_1: u16 = 79;
    pub const KP_2: u16 = 80;
    pub const KP_3: u16 = 81;
    pub const KP_0: u16 = 82;
    pub const KP_DOT: u16 = 83;
    pub const F11: u16 = 87;
    pub const F12: u16 = 88;
    pub const KP_ENTER: u16 = 96;
    pub const CTRL_RIGHT: u16 = 97;
    pub const KP_SLASH: u16 = 98;
    pub const ALT_RIGHT: u16 = 100;
    pub const HOME: u16 = 102;
    pub const UP: u16 = 103;
    pub const PAGE_UP: u16 = 104;
    pub const LEFT: u16 = 105;
    pub const RIGHT: u16 = 106;
    pub const END: u16 = 107;
    pub const DOWN: u16 = 108;
    pub const PAGE_DOWN: u16 = 109;
    pub const INSERT: u16 = 110;
    pub const DELETE: u16 = 111;
}

/// Pointer button codes in the internal input code space.
pub mod button {
    pub use super::BUTTON_CODE_BASE as BASE;
    pub const LEFT: u16 = 0x110;
    pub const RIGHT: u16 = 0x111;
    pub const MIDDLE: u16 = 0x112;
    pub const TOUCH: u16 = 0x14a;
}

/// Relative axis codes in the internal input code space.
pub mod rel {
    pub const X: u16 = 0x00;
    pub const Y: u16 = 0x01;
    pub const WHEEL: u16 = 0x08;
}

/// Absolute axis codes in the internal input code space.
pub mod abs {
    pub const X: u16 = 0x00;
    pub const Y: u16 = 0x01;
    pub const MT_SLOT: u16 = 0x2f;
    pub const MT_FIRST: u16 = 0x2f;
    pub const MT_LAST: u16 = 0x3d;
    pub const MAX: u16 = 0x3f;
}

/// Modifier state.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers(pub u8);

impl Modifiers {
    pub const NONE: Self = Self(0);
    pub const SHIFT: Self = Self(1 << 0);
    pub const CTRL: Self = Self(1 << 1);
    pub const ALT: Self = Self(1 << 2);
    pub const CAPS: Self = Self(1 << 3);

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl core::ops::BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Modifier controlled by a key code, if any.
pub const fn modifier_for_key(code: u16) -> Option<Modifiers> {
    match code {
        key::SHIFT_LEFT | key::SHIFT_RIGHT => Some(Modifiers::SHIFT),
        key::CTRL_LEFT | key::CTRL_RIGHT => Some(Modifiers::CTRL),
        key::ALT_LEFT | key::ALT_RIGHT => Some(Modifiers::ALT),
        key::CAPS_LOCK => Some(Modifiers::CAPS),
        _ => None,
    }
}

/// One queued event plus its source device.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventRecord {
    pub who: u32,
    pub event: InputEvent,
}

impl EventRecord {
    pub const EMPTY: Self = Self {
        who: 0,
        event: InputEvent::EMPTY,
    };
}

/// Result of a queue push.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushOutcome {
    Queued,
    Dropped,
}

/// Result of a batched read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadOutcome {
    pub count: usize,
    pub batch_complete: bool,
    pub syn_dropped: bool,
}

/// Capacity of [`EventQueue`].
pub const EVENT_QUEUE_CAPACITY: usize = 256;

/// Bounded, allocation-free evdev event queue.
///
/// Events are stored in arrival order. `push` tags them with the queue's `who`
/// (source device id) and preserves their timestamp; `push_at`, `push_now` and
/// `set_now` inject a timestamp for host tests and the kernel glue. When the
/// queue is full, new events are dropped and a single synthetic
/// `EV_SYN`/`SYN_DROPPED` record is delivered before the queued data, which
/// matches the evdev overflow contract.
pub struct EventQueue {
    slots: [EventRecord; EVENT_QUEUE_CAPACITY],
    head: usize,
    len: usize,
    who: u32,
    now_sec: i64,
    now_usec: i64,
    modifiers: Modifiers,
    dropped: u64,
    batches: u64,
    pending: bool,
    overflowed: bool,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl EventQueue {
    pub const fn new() -> Self {
        Self {
            slots: [EventRecord::EMPTY; EVENT_QUEUE_CAPACITY],
            head: 0,
            len: 0,
            who: 0,
            now_sec: 0,
            now_usec: 0,
            modifiers: Modifiers::NONE,
            dropped: 0,
            batches: 0,
            pending: false,
            overflowed: false,
        }
    }

    /// Build a queue tagged with a source device id.
    pub const fn with_who(who: u32) -> Self {
        Self { who, ..Self::new() }
    }

    pub const fn who(&self) -> u32 {
        self.who
    }

    pub fn set_who(&mut self, who: u32) {
        self.who = who;
    }

    pub const fn now(&self) -> (i64, i64) {
        (self.now_sec, self.now_usec)
    }

    /// Set the clock used by [`Self::push_now`] and synthetic SYN_DROPPED.
    pub fn set_now(&mut self, sec: i64, usec: i64) {
        self.now_sec = sec;
        self.now_usec = usec;
    }

    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub const fn is_full(&self) -> bool {
        self.len >= EVENT_QUEUE_CAPACITY
    }

    pub const fn dropped(&self) -> u64 {
        self.dropped
    }

    pub const fn batches(&self) -> u64 {
        self.batches
    }

    /// True when events arrived after the last `SYN_REPORT`.
    pub const fn pending_batch(&self) -> bool {
        self.pending
    }

    /// Enqueue with the queue's source id, preserving the event timestamp.
    pub fn push(&mut self, event: InputEvent) -> PushOutcome {
        self.push_record(EventRecord {
            who: self.who,
            event,
        })
    }

    /// Enqueue with an explicit source id.
    pub fn push_with_who(&mut self, who: u32, event: InputEvent) -> PushOutcome {
        self.push_record(EventRecord { who, event })
    }

    /// Enqueue and overwrite the timestamp.
    pub fn push_at(&mut self, sec: i64, usec: i64, event: InputEvent) -> PushOutcome {
        self.push(event.stamped(sec, usec))
    }

    /// Enqueue stamped with the injected clock.
    pub fn push_now(&mut self, event: InputEvent) -> PushOutcome {
        let (sec, usec) = self.now();
        self.push_at(sec, usec, event)
    }

    fn push_record(&mut self, record: EventRecord) -> PushOutcome {
        if self.is_full() {
            self.dropped = self.dropped.saturating_add(1);
            self.overflowed = true;
            self.pending = false;
            self.modifiers = Modifiers::NONE;
            return PushOutcome::Dropped;
        }
        let tail = (self.head + self.len) % EVENT_QUEUE_CAPACITY;
        self.slots[tail] = record;
        self.len += 1;
        self.track(record.event);
        PushOutcome::Queued
    }

    fn track(&mut self, event: InputEvent) {
        if event.kind == EventType::Syn {
            if event.code == syn::SYN_REPORT {
                self.pending = false;
                self.batches = self.batches.saturating_add(1);
            } else if event.code == syn::SYN_DROPPED {
                self.pending = false;
            }
            return;
        }
        self.pending = true;
        if event.kind != EventType::Key && event.kind != EventType::Button {
            return;
        }
        let Some(modifier) = modifier_for_key(event.code) else {
            return;
        };
        if modifier == Modifiers::CAPS {
            if event.value == key_state::PRESS {
                self.modifiers = Modifiers(self.modifiers.0 ^ modifier.0);
            }
        } else if event.value == key_state::PRESS {
            self.modifiers = self.modifiers.union(modifier);
        } else if event.value == key_state::RELEASE {
            self.modifiers = Modifiers(self.modifiers.0 & !modifier.0);
        }
    }

    fn synthetic_syn_dropped(&self) -> EventRecord {
        EventRecord {
            who: self.who,
            event: InputEvent {
                sec: self.now_sec,
                usec: self.now_usec,
                kind: EventType::Syn,
                code: syn::SYN_DROPPED,
                value: 0,
            },
        }
    }

    /// Pop one record, delivering the synthetic SYN_DROPPED first on overflow.
    pub fn pop(&mut self) -> Option<EventRecord> {
        if self.overflowed {
            self.overflowed = false;
            self.pending = false;
            return Some(self.synthetic_syn_dropped());
        }
        if self.len == 0 {
            return None;
        }
        let record = self.slots[self.head];
        self.head = (self.head + 1) % EVENT_QUEUE_CAPACITY;
        self.len -= 1;
        Some(record)
    }

    /// Read complete batches: stop after `SYN_REPORT` or `SYN_DROPPED`.
    ///
    /// A partial batch (no terminating SYN) is returned when no more records
    /// are queued; callers can inspect [`Self::pending_batch`].
    pub fn read(&mut self, out: &mut [EventRecord]) -> ReadOutcome {
        let mut result = ReadOutcome::default();
        while result.count < out.len() {
            let Some(record) = self.pop() else {
                break;
            };
            let is_report = record.event.is(EventType::Syn, syn::SYN_REPORT);
            let is_dropped = record.event.is(EventType::Syn, syn::SYN_DROPPED);
            out[result.count] = record;
            result.count += 1;
            if is_dropped {
                result.syn_dropped = true;
                break;
            }
            if is_report {
                result.batch_complete = true;
                break;
            }
        }
        result
    }
}

/// Map an evdev key code to a US-layout ASCII byte.
///
/// Returns `None` for non-printable keys such as arrows and function keys.
/// Control keys are returned as bytes (CR, DEL, TAB, ESC) so a terminal line
/// discipline can apply `ICRNL` in canonical mode while raw readers receive CR
/// directly. CTRL/ALT are left to the caller.
pub const fn ascii(code: u16, modifiers: Modifiers) -> Option<u8> {
    let shifted = modifiers.contains(Modifiers::SHIFT) ^ modifiers.contains(Modifiers::CAPS);
    let shift = modifiers.contains(Modifiers::SHIFT);
    match code {
        16..=25 => Some(letter(QWERTY[(code - 16) as usize], shifted)),
        30..=38 => Some(letter(HOME[(code - 30) as usize], shifted)),
        44..=50 => Some(letter(BOTTOM[(code - 44) as usize], shifted)),
        2..=11 => Some(if shift {
            shifted_digit(code)
        } else if code == key::DIGIT_0 {
            b'0'
        } else {
            b'1' + (code - key::DIGIT_1) as u8
        }),
        key::LEFT_BRACKET => Some(if shift { b'{' } else { b'[' }),
        key::RIGHT_BRACKET => Some(if shift { b'}' } else { b']' }),
        key::SEMICOLON => Some(if shift { b':' } else { b';' }),
        key::APOSTROPHE => Some(if shift { b'"' } else { b'\'' }),
        key::GRAVE => Some(if shift { b'~' } else { b'`' }),
        key::MINUS => Some(if shift { b'_' } else { b'-' }),
        key::EQUAL => Some(if shift { b'+' } else { b'=' }),
        key::BACKSLASH => Some(if shift { b'|' } else { b'\\' }),
        key::COMMA => Some(if shift { b'<' } else { b',' }),
        key::DOT => Some(if shift { b'>' } else { b'.' }),
        key::SLASH => Some(if shift { b'?' } else { b'/' }),
        key::KP_MULTIPLY => Some(b'*'),
        key::KP_MINUS => Some(b'-'),
        key::KP_PLUS => Some(b'+'),
        key::KP_SLASH => Some(b'/'),
        key::KP_0 => Some(b'0'),
        key::KP_1 => Some(b'1'),
        key::KP_2 => Some(b'2'),
        key::KP_3 => Some(b'3'),
        key::KP_4 => Some(b'4'),
        key::KP_5 => Some(b'5'),
        key::KP_6 => Some(b'6'),
        key::KP_7 => Some(b'7'),
        key::KP_8 => Some(b'8'),
        key::KP_9 => Some(b'9'),
        key::KP_DOT => Some(b'.'),
        key::KP_ENTER => Some(b'\r'),
        key::SPACE => Some(b' '),
        key::ENTER => Some(b'\r'),
        key::BACKSPACE => Some(0x7f),
        key::TAB => Some(b'\t'),
        key::ESC => Some(0x1b),
        _ => None,
    }
}

/// Maximum bytes emitted for one key press on the console input queue.
pub const KEY_SEQUENCE_MAX: usize = 8;

/// Bytes queued for the foreground terminal reader by one key event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeySequence {
    bytes: [u8; KEY_SEQUENCE_MAX],
    len: usize,
}

impl KeySequence {
    /// Build a one-byte sequence.
    pub const fn single(byte: u8) -> Self {
        let mut bytes = [0; KEY_SEQUENCE_MAX];
        bytes[0] = byte;
        Self { bytes, len: 1 }
    }

    /// Copy a short byte slice into a sequence.
    pub const fn from_bytes(source: &[u8]) -> Self {
        let mut bytes = [0; KEY_SEQUENCE_MAX];
        let mut index = 0;
        while index < source.len() && index < KEY_SEQUENCE_MAX {
            bytes[index] = source[index];
            index += 1;
        }
        Self { bytes, len: index }
    }

    /// Borrow the translated bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

fn control_byte(code: u16, modifiers: Modifiers) -> Option<u8> {
    let base = ascii(code, Modifiers(modifiers.0 & !Modifiers::CTRL.0))?;
    match base {
        b'a'..=b'z'
        | b'A'..=b'Z'
        | b'@'
        | b'['
        | b'\\'
        | b']'
        | b'^'
        | b'_'
        | b'{'
        | b'|'
        | b'}'
        | b'~'
        | b' ' => Some(base & 0x1f),
        _ => None,
    }
}

/// Map an evdev key code to the bytes a console terminal reader expects.
///
/// Enter and keypad Enter produce CR so canonical mode can apply `ICRNL`
/// while raw readers receive CR directly. Cursor, navigation and function keys
/// produce xterm-style escape sequences. Returns `None` for unmapped keys.
pub fn terminal_key(code: u16, modifiers: Modifiers) -> Option<KeySequence> {
    if modifiers.contains(Modifiers::CTRL)
        && let Some(byte) = control_byte(code, modifiers)
    {
        return Some(KeySequence::single(byte));
    }
    let shifted = modifiers.contains(Modifiers::SHIFT);
    match code {
        key::LEFT => Some(KeySequence::from_bytes(b"\x1b[D")),
        key::RIGHT => Some(KeySequence::from_bytes(b"\x1b[C")),
        key::UP => Some(KeySequence::from_bytes(b"\x1b[A")),
        key::DOWN => Some(KeySequence::from_bytes(b"\x1b[B")),
        key::HOME => Some(KeySequence::from_bytes(b"\x1b[H")),
        key::END => Some(KeySequence::from_bytes(b"\x1b[F")),
        key::PAGE_UP => Some(KeySequence::from_bytes(b"\x1b[5~")),
        key::PAGE_DOWN => Some(KeySequence::from_bytes(b"\x1b[6~")),
        key::INSERT => Some(KeySequence::from_bytes(b"\x1b[2~")),
        key::DELETE => Some(KeySequence::from_bytes(b"\x1b[3~")),
        key::TAB if shifted => Some(KeySequence::from_bytes(b"\x1b[Z")),
        key::F1 => Some(KeySequence::from_bytes(b"\x1bOP")),
        key::F2 => Some(KeySequence::from_bytes(b"\x1bOQ")),
        key::F3 => Some(KeySequence::from_bytes(b"\x1bOR")),
        key::F4 => Some(KeySequence::from_bytes(b"\x1bOS")),
        key::F5 => Some(KeySequence::from_bytes(b"\x1b[15~")),
        key::F6 => Some(KeySequence::from_bytes(b"\x1b[17~")),
        key::F7 => Some(KeySequence::from_bytes(b"\x1b[18~")),
        key::F8 => Some(KeySequence::from_bytes(b"\x1b[19~")),
        key::F9 => Some(KeySequence::from_bytes(b"\x1b[20~")),
        key::F10 => Some(KeySequence::from_bytes(b"\x1b[21~")),
        key::F11 => Some(KeySequence::from_bytes(b"\x1b[23~")),
        key::F12 => Some(KeySequence::from_bytes(b"\x1b[24~")),
        _ => ascii(code, modifiers).map(KeySequence::single),
    }
}

const QWERTY: [u8; 10] = *b"qwertyuiop";
const HOME: [u8; 9] = *b"asdfghjkl";
const BOTTOM: [u8; 7] = *b"zxcvbnm";

const fn letter(base: u8, shifted: bool) -> u8 {
    if shifted { base - 32 } else { base }
}

const fn shifted_digit(code: u16) -> u8 {
    match code {
        2 => b'!',
        3 => b'@',
        4 => b'#',
        5 => b'$',
        6 => b'%',
        7 => b'^',
        8 => b'&',
        9 => b'*',
        10 => b'(',
        11 => b')',
        _ => 0,
    }
}

/// Non-text key actions needed by the console shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    Ascii(u8),
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Delete,
}

/// Map a key code to text or a cursor/editing action.
pub const fn key_action(code: u16, modifiers: Modifiers) -> Option<KeyAction> {
    match code {
        key::LEFT => Some(KeyAction::Left),
        key::RIGHT => Some(KeyAction::Right),
        key::UP => Some(KeyAction::Up),
        key::DOWN => Some(KeyAction::Down),
        key::HOME => Some(KeyAction::Home),
        key::END => Some(KeyAction::End),
        key::PAGE_UP => Some(KeyAction::PageUp),
        key::PAGE_DOWN => Some(KeyAction::PageDown),
        key::INSERT => Some(KeyAction::Insert),
        key::DELETE => Some(KeyAction::Delete),
        _ => match ascii(code, modifiers) {
            Some(byte) => Some(KeyAction::Ascii(byte)),
            None => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_codes() {
        assert_eq!(key::ESC, 1);
        assert_eq!(key::ENTER, 28);
        assert_eq!(key::A, 30);
        assert_eq!(key::SPACE, 57);
        assert_eq!(key::UP, 103);
    }

    #[test]
    fn modifiers() {
        let m = Modifiers::SHIFT | Modifiers::CTRL;
        assert!(m.contains(Modifiers::SHIFT));
        assert!(!m.contains(Modifiers::ALT));
    }
}
