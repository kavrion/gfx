//! Neutral DRM/KMS vocabulary: errors, identities, limits and capabilities.
//!
//! Linux ioctl numbers, `drm_*` uAPI structures and UAPI constant values live
//! in the `abi-linux` personality; this module holds the display model used
//! by the kernel, backends and the mock device.

use core::fmt;

/// Driver name reported by the version query.
pub const DRIVER_NAME: &str = "kavrion";
/// Driver date reported by the version query.
pub const DRIVER_DATE: &str = "20261211";
/// Driver description reported by the version query.
pub const DRIVER_DESC: &str = "Kavrion DRM/KMS dumb scanout";

/// Maximum dumb-buffer width accepted by the device model.
pub const MAX_DUMB_WIDTH: u32 = 4096;
/// Maximum dumb-buffer height accepted by the device model.
pub const MAX_DUMB_HEIGHT: u32 = 4096;
/// Dumb scanline pitch alignment in bytes.
pub const DUMB_PITCH_ALIGN: u32 = 64;
/// Maximum pitch for a 4096-pixel-wide 32 bpp buffer.
pub const MAX_DUMB_PITCH: u32 = 16384;
/// Total dumb-buffer budget per device (256 MiB).
pub const MAX_DUMB_BYTES: u64 = 256 * 1024 * 1024;
/// Maximum live dumb handles per file.
pub const MAX_DUMB_HANDLES: usize = 64;
/// Maximum live framebuffers per file.
pub const MAX_FRAMEBUFFERS: usize = 64;
/// Maximum client name bytes accepted by the neutral client state.
pub const CLIENT_NAME_MAX: usize = 64;

/// CRTC id exposed by [`super::MockDrm`].
pub const MOCK_CRTC_ID: u32 = 1;
/// Encoder id exposed by [`super::MockDrm`].
pub const MOCK_ENCODER_ID: u32 = 1;
/// Connector id exposed by [`super::MockDrm`].
pub const MOCK_CONNECTOR_ID: u32 = 1;
/// Per-file auth magic exposed by [`super::MockDrm`].
pub const MOCK_MAGIC: u32 = 0x4b56_524e;

/// Neutral DRM/KMS errors translated to `errno` by the ABI personality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrmError {
    NotFound,
    OutOfMemory,
    Busy,
    InvalidArgument,
    NotSupported,
    NoSpace,
    AccessDenied,
    OperationNotSupported,
}

impl fmt::Display for DrmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NotFound => "not found",
            Self::OutOfMemory => "out of memory",
            Self::Busy => "busy",
            Self::InvalidArgument => "invalid argument",
            Self::NotSupported => "not supported",
            Self::NoSpace => "no space left",
            Self::AccessDenied => "permission denied",
            Self::OperationNotSupported => "operation not supported",
        };
        formatter.write_str(text)
    }
}

/// High-level driver identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverVersion {
    pub major: i32,
    pub minor: i32,
    pub patchlevel: i32,
    pub name: &'static str,
    pub date: &'static str,
    pub description: &'static str,
}

impl DriverVersion {
    pub const KAVRION: Self = Self {
        major: 1,
        minor: 0,
        patchlevel: 0,
        name: DRIVER_NAME,
        date: DRIVER_DATE,
        description: DRIVER_DESC,
    };
}

impl Default for DriverVersion {
    fn default() -> Self {
        Self::KAVRION
    }
}

/// Dumb-buffer allocation limits exposed by a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DumbLimits {
    pub max_width: u32,
    pub max_height: u32,
    pub max_pitch: u32,
    pub pitch_alignment: u32,
    pub max_buffer_bytes: u64,
    pub max_handles: usize,
}

impl DumbLimits {
    pub const KAVRION: Self = Self {
        max_width: MAX_DUMB_WIDTH,
        max_height: MAX_DUMB_HEIGHT,
        max_pitch: MAX_DUMB_PITCH,
        pitch_alignment: DUMB_PITCH_ALIGN,
        max_buffer_bytes: MAX_DUMB_BYTES,
        max_handles: MAX_DUMB_HANDLES,
    };
}

impl Default for DumbLimits {
    fn default() -> Self {
        Self::KAVRION
    }
}

/// Display mode geometry with refresh rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KmsMode {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
}

impl KmsMode {
    pub const fn new(width: u32, height: u32, refresh_hz: u32) -> Self {
        Self {
            width,
            height,
            refresh_hz,
        }
    }
}

/// Device capability identifiers in the neutral model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    DumbBuffer,
    VblankHighCrtc,
    DumbPreferredDepth,
    DumbPreferShadow,
    Prime,
    TimestampMonotonic,
    AsyncPageFlip,
    CursorWidth,
    CursorHeight,
    AddFb2Modifiers,
    PageFlipTarget,
    CrtcInVblankEvent,
    Syncobj,
    SyncobjTimeline,
    AtomicAsyncPageFlip,
}

/// Typed capability value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapValue {
    Bool(bool),
    Count(u64),
    Prime { import: bool, export: bool },
}

/// Per-file client capability identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientCapability {
    Stereo3d,
    UniversalPlanes,
    Atomic,
    AspectRatio,
    WritebackConnectors,
    CursorPlaneHotspot,
    PlaneColorPipeline,
}

/// KMS object kinds used by property queries and atomic commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ObjectType {
    #[default]
    Any,
    Crtc,
    Connector,
    Encoder,
    Mode,
    Property,
    Fb,
    Blob,
    Plane,
}

/// Pixel formats supported by the neutral display pipeline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayFormat {
    #[default]
    Xrgb8888,
    Argb8888,
}

/// Buffer layout modifier. `LINEAR` is the only layout supported by the
/// software backends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormatModifier(pub u64);

impl FormatModifier {
    pub const LINEAR: Self = Self(0);
}

/// Display power management state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dpms {
    #[default]
    On,
    Standby,
    Suspend,
    Off,
}

impl Dpms {
    pub const fn as_u64(self) -> u64 {
        match self {
            Self::On => 0,
            Self::Standby => 1,
            Self::Suspend => 2,
            Self::Off => 3,
        }
    }

    pub const fn from_u64(value: u64) -> Option<Self> {
        match value {
            0 => Some(Self::On),
            1 => Some(Self::Standby),
            2 => Some(Self::Suspend),
            3 => Some(Self::Off),
            _ => None,
        }
    }
}

/// Connector connection state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectionState {
    Connected,
    Disconnected,
    #[default]
    Unknown,
}

/// Connector type in the neutral kind model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectorType {
    #[default]
    Unknown,
    Vga,
    DviI,
    DviD,
    DviA,
    Composite,
    SVideo,
    Lvds,
    Component,
    NinePinDin,
    DisplayPort,
    HdmiA,
    HdmiB,
    Tv,
    Edp,
    Virtual,
    Dsi,
    Dpi,
    Writeback,
    Spi,
    Usb,
}

/// Encoder type in the neutral kind model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EncoderType {
    #[default]
    None,
    Dac,
    Tmds,
    Lvds,
    Virtual,
    Dsi,
    Dpi,
    Other(u32),
}

/// Counts and limits returned by resource enumeration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceInfo {
    pub count_fbs: u32,
    pub count_crtcs: u32,
    pub count_connectors: u32,
    pub count_encoders: u32,
    pub min_width: u32,
    pub max_width: u32,
    pub min_height: u32,
    pub max_height: u32,
}

/// Current CRTC state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CrtcState {
    pub id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub mode: Option<KmsMode>,
    pub connector_id: u32,
}

impl CrtcState {
    pub const fn is_enabled(&self) -> bool {
        self.fb_id != 0
    }
}

/// Encoder state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncoderInfo {
    pub id: u32,
    pub encoder_type: EncoderType,
    pub crtc_id: u32,
    pub possible_crtcs: u32,
    pub possible_clones: u32,
}

/// Connector state and array counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConnectorInfo {
    pub id: u32,
    pub encoder_id: u32,
    pub connector_type: ConnectorType,
    pub connector_type_id: u32,
    pub connection: ConnectionState,
    pub mm_width: u32,
    pub mm_height: u32,
    pub subpixel: u32,
    pub encoder_count: u32,
    pub mode_count: u32,
    pub props_count: u32,
}

impl ConnectorInfo {
    pub const fn is_connected(&self) -> bool {
        matches!(self.connection, ConnectionState::Connected)
    }
}

/// High-level `SETCRTC` request. `fb_id = 0` disables the CRTC.
#[derive(Clone, Copy, Debug)]
pub struct SetCrtcRequest<'a> {
    pub crtc_id: u32,
    pub fb_id: u32,
    pub x: u32,
    pub y: u32,
    pub mode: Option<KmsMode>,
    pub connectors: &'a [u32],
}

impl<'a> SetCrtcRequest<'a> {
    pub const fn new(
        crtc_id: u32,
        fb_id: u32,
        mode: Option<KmsMode>,
        connectors: &'a [u32],
    ) -> Self {
        Self {
            crtc_id,
            fb_id,
            x: 0,
            y: 0,
            mode,
            connectors,
        }
    }
}

/// Rounds `value` up to a multiple of `alignment`.
pub const fn align_up(value: u32, alignment: u32) -> Option<u32> {
    if alignment == 0 {
        return None;
    }
    let remainder = value % alignment;
    if remainder == 0 {
        Some(value)
    } else {
        value.checked_add(alignment - remainder)
    }
}

/// Pitch of a 32 bpp dumb buffer: `align_up(width * 4, 64)`.
pub const fn dumb_pitch(width: u32) -> Option<u32> {
    match width.checked_mul(4) {
        Some(row_bytes) => align_up(row_bytes, DUMB_PITCH_ALIGN),
        None => None,
    }
}
