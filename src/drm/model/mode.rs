//! Neutral display modes, page flips, vblank, planes and events.

use alloc::vec::Vec;

use super::types::{DisplayFormat, KmsMode};

/// Capacity of a display mode name including the trailing NUL.
pub const MODE_NAME_CAPACITY: usize = 32;
/// Neutral service-side cap on clips accepted in one dirty-framebuffer update.
///
/// Personality-specific wire limits are enforced by the ABI layer.
pub const MAX_DIRTY_CLIPS: u32 = 1024;

/// Display mode type flags in semantic form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeType {
    pub preferred: bool,
    pub driver: bool,
}

impl ModeType {
    pub const EMPTY: Self = Self {
        preferred: false,
        driver: false,
    };
    pub const PREFERRED: Self = Self {
        preferred: true,
        driver: false,
    };
    pub const DRIVER: Self = Self {
        preferred: false,
        driver: true,
    };

    pub const fn is_empty(self) -> bool {
        !self.preferred && !self.driver
    }

    pub const fn union(self, other: Self) -> Self {
        Self {
            preferred: self.preferred || other.preferred,
            driver: self.driver || other.driver,
        }
    }

    pub const fn contains(self, other: Self) -> bool {
        (!other.preferred || self.preferred) && (!other.driver || self.driver)
    }
}

/// A display timing mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayMode {
    /// Pixel clock in kHz.
    pub clock: u32,
    pub hdisplay: u16,
    pub hsync_start: u16,
    pub hsync_end: u16,
    pub htotal: u16,
    pub hskew: u16,
    pub vdisplay: u16,
    pub vsync_start: u16,
    pub vsync_end: u16,
    pub vtotal: u16,
    pub vscan: u16,
    pub vrefresh: u32,
    pub flags: u32,
    pub mode_type: ModeType,
    pub name: [u8; MODE_NAME_CAPACITY],
}

impl DisplayMode {
    /// Builds a plausible progressive mode.
    pub const fn new(width: u32, height: u32, refresh_hz: u32) -> Self {
        let htotal = width + 160;
        let hsync_start = width + 24;
        let hsync_end = width + 136;
        let vtotal = height + 30;
        let vsync_start = height + 3;
        let vsync_end = height + 6;
        Self {
            clock: htotal * vtotal * refresh_hz / 1000,
            hdisplay: width as u16,
            hsync_start: hsync_start as u16,
            hsync_end: hsync_end as u16,
            htotal: htotal as u16,
            hskew: 0,
            vdisplay: height as u16,
            vsync_start: vsync_start as u16,
            vsync_end: vsync_end as u16,
            vtotal: vtotal as u16,
            vscan: 0,
            vrefresh: refresh_hz,
            flags: 0,
            mode_type: ModeType::PREFERRED.union(ModeType::DRIVER),
            name: mode_name(width, height),
        }
    }

    /// Visible geometry as `(width, height, refresh_hz)`.
    pub const fn geometry(&self) -> (u32, u32, u32) {
        (self.hdisplay as u32, self.vdisplay as u32, self.vrefresh)
    }

    /// Mode name without the trailing NUL, as ASCII bytes.
    pub fn name_bytes(&self) -> &[u8] {
        let end = self
            .name
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(MODE_NAME_CAPACITY);
        &self.name[..end]
    }
}

impl From<DisplayMode> for KmsMode {
    fn from(mode: DisplayMode) -> Self {
        let (width, height, refresh_hz) = mode.geometry();
        Self {
            width,
            height,
            refresh_hz,
        }
    }
}

impl From<KmsMode> for DisplayMode {
    fn from(mode: KmsMode) -> Self {
        Self::new(mode.width, mode.height, mode.refresh_hz)
    }
}

const fn write_decimal(
    mut buf: [u8; MODE_NAME_CAPACITY],
    mut pos: usize,
    mut value: u32,
) -> ([u8; MODE_NAME_CAPACITY], usize) {
    if value == 0 {
        buf[pos] = b'0';
        return (buf, pos + 1);
    }
    let mut digits = [0u8; 10];
    let mut len = 0;
    while value > 0 {
        digits[len] = b'0' + (value % 10) as u8;
        value /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        buf[pos] = digits[len];
        pos += 1;
    }
    (buf, pos)
}

const fn mode_name(width: u32, height: u32) -> [u8; MODE_NAME_CAPACITY] {
    let (mut buf, pos) = write_decimal([0u8; MODE_NAME_CAPACITY], 0, width);
    buf[pos] = b'x';
    let (buf, _) = write_decimal(buf, pos + 1, height);
    buf
}

/// Page-flip request flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageFlipFlags(pub u32);

impl PageFlipFlags {
    pub const EMPTY: Self = Self(0);
    pub const EVENT: Self = Self(1 << 8);
    pub const ASYNC: Self = Self(1 << 9);
    pub const TARGET_ABSOLUTE: Self = Self(1 << 10);
    pub const TARGET_RELATIVE: Self = Self(1 << 11);
    pub const TARGET: Self = Self(Self::TARGET_ABSOLUTE.0 | Self::TARGET_RELATIVE.0);
    pub const ALL: Self = Self(Self::EVENT.0 | Self::ASYNC.0 | Self::TARGET.0);

    pub const fn raw(self) -> u32 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Page-flip request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageFlip {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: PageFlipFlags,
    pub user_data: u64,
}

impl PageFlip {
    /// Builds a synchronous page-flip request (`flags` empty).
    pub const fn new(crtc_id: u32, fb_id: u32, user_data: u64) -> Self {
        Self {
            crtc_id,
            fb_id,
            flags: PageFlipFlags::EMPTY,
            user_data,
        }
    }
}

/// Vblank wait kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VblankKind {
    #[default]
    Absolute,
    Relative,
}

/// Vblank wait request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VblankRequest {
    pub kind: VblankKind,
    pub sequence: u32,
    pub signal: u64,
    pub event: bool,
}

/// Vblank wait reply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VblankReply {
    pub kind: VblankKind,
    pub sequence: u32,
    pub tval_sec: i64,
    pub tval_usec: i64,
}

/// CRTC sequence event request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SequenceRequest {
    pub crtc_id: u32,
    pub relative: bool,
    pub next_on_miss: bool,
    pub sequence: u64,
    pub user_data: u64,
}

/// Plane update request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlaneRequest {
    pub plane_id: u32,
    pub crtc_id: u32,
    pub fb_id: u32,
    pub flags: u32,
    pub crtc_x: i32,
    pub crtc_y: i32,
    pub crtc_w: u32,
    pub crtc_h: u32,
    pub src_x: u32,
    pub src_y: u32,
    pub src_h: u32,
    pub src_w: u32,
}

/// Dirty-framebuffer clip rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipRect {
    pub x1: i16,
    pub y1: i16,
    pub x2: i16,
    pub y2: i16,
}

/// Dirty-framebuffer flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyFlags(pub u32);

impl DirtyFlags {
    pub const EMPTY: Self = Self(0);
    pub const ANNOTATE_COPY: Self = Self(1 << 8);
    pub const ANNOTATE_FILL: Self = Self(1 << 9);
    pub const ALL: Self = Self(Self::ANNOTATE_COPY.0 | Self::ANNOTATE_FILL.0);

    pub const fn raw(self) -> u32 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Property blob data exposed by a backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobData {
    Raw(Vec<u8>),
    Mode(DisplayMode),
    InFormats(Vec<DisplayFormat>),
}

/// DRM event queued for userland `read()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrmEvent {
    Vblank {
        user_data: u64,
        tv_sec: u32,
        tv_usec: u32,
        sequence: u32,
        crtc_id: u32,
    },
    FlipComplete {
        user_data: u64,
        tv_sec: u32,
        tv_usec: u32,
        sequence: u32,
        crtc_id: u32,
    },
    CrtcSequence {
        user_data: u64,
        time_ns: i64,
        sequence: u64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_type_is_semantic() {
        assert!(ModeType::EMPTY.is_empty());
        assert_eq!(
            ModeType::EMPTY.union(ModeType::PREFERRED),
            ModeType::PREFERRED
        );
        let both = ModeType::PREFERRED.union(ModeType::DRIVER);
        assert!(both.preferred && both.driver);
        assert!(both.contains(ModeType::PREFERRED));
        assert!(both.contains(ModeType::DRIVER));
        assert!(!ModeType::PREFERRED.contains(ModeType::DRIVER));
        let mode = DisplayMode::new(800, 600, 60);
        assert_eq!(mode.mode_type, both);
        assert_eq!(mode.name_bytes(), b"800x600");
    }

    #[test]
    fn flag_sets_use_neutral_nonzero_bits() {
        let flip = [
            PageFlipFlags::EVENT,
            PageFlipFlags::ASYNC,
            PageFlipFlags::TARGET_ABSOLUTE,
            PageFlipFlags::TARGET_RELATIVE,
        ];
        for flag in flip {
            assert!(flag.raw() >= 1 << 8);
            assert_eq!(flag.raw().count_ones(), 1);
            assert!(PageFlipFlags::ALL.contains(flag));
        }
        assert_eq!(
            PageFlipFlags::TARGET,
            PageFlipFlags::TARGET_ABSOLUTE.union(PageFlipFlags::TARGET_RELATIVE)
        );
        assert!(PageFlipFlags::EMPTY.is_empty());
        assert!(!PageFlipFlags::EVENT.is_empty());

        let dirty = [DirtyFlags::ANNOTATE_COPY, DirtyFlags::ANNOTATE_FILL];
        for flag in dirty {
            assert!(flag.raw() >= 1 << 8);
            assert!(DirtyFlags::ALL.contains(flag));
        }
        assert_eq!(
            DirtyFlags::ALL,
            DirtyFlags::ANNOTATE_COPY.union(DirtyFlags::ANNOTATE_FILL)
        );
    }
}
