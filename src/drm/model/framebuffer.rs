//! Neutral dumb-buffer and framebuffer descriptions.

use super::types::{DisplayFormat, FormatModifier};

/// Dumb-buffer creation request/reply object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DumbBuffer {
    pub height: u32,
    pub width: u32,
    pub bpp: u32,
    pub flags: u32,
    pub handle: u32,
    pub pitch: u32,
    pub size: u64,
}

impl DumbBuffer {
    /// Builds a dumb-buffer allocation request; `handle`, `pitch` and `size`
    /// are output fields.
    pub const fn new(width: u32, height: u32, bpp: u32) -> Self {
        Self {
            height,
            width,
            bpp,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        }
    }

    /// Bytes needed for `pitch * height` (0 until the kernel fills `pitch`).
    pub const fn required_size(&self) -> u64 {
        (self.pitch as u64).saturating_mul(self.height as u64)
    }
}

/// Framebuffer flags in the neutral model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FramebufferFlags(pub u32);

impl FramebufferFlags {
    pub const EMPTY: Self = Self(0);
    pub const INTERLACED: Self = Self(1 << 8);
    pub const MODIFIERS: Self = Self(1 << 9);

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

/// Legacy framebuffer description (`ADDFB`/`GETFB`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FramebufferDesc {
    pub fb_id: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u32,
    pub depth: u32,
    pub handle: u32,
}

/// Extended framebuffer description (`ADDFB2`/`GETFB2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramebufferDesc2 {
    pub fb_id: u32,
    pub width: u32,
    pub height: u32,
    pub pixel_format: DisplayFormat,
    pub flags: FramebufferFlags,
    pub handles: [u32; 4],
    pub pitches: [u32; 4],
    pub offsets: [u32; 4],
    pub modifier: [FormatModifier; 4],
}

impl Default for FramebufferDesc2 {
    fn default() -> Self {
        Self {
            fb_id: 0,
            width: 0,
            height: 0,
            pixel_format: DisplayFormat::Xrgb8888,
            flags: FramebufferFlags::EMPTY,
            handles: [0; 4],
            pitches: [0; 4],
            offsets: [0; 4],
            modifier: [FormatModifier::LINEAR; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framebuffer_flags_use_neutral_bits() {
        let known = FramebufferFlags::INTERLACED.union(FramebufferFlags::MODIFIERS);
        assert!(FramebufferFlags::EMPTY.is_empty());
        for flag in [FramebufferFlags::INTERLACED, FramebufferFlags::MODIFIERS] {
            assert!(flag.raw() >= 1 << 8);
            assert_eq!(flag.raw().count_ones(), 1);
            assert!(known.contains(flag));
        }
        assert!(!FramebufferFlags::INTERLACED.contains(FramebufferFlags::MODIFIERS));
    }
}
