//! Neutral DRM/KMS model types.

pub mod framebuffer;
pub mod mode;
pub mod types;

pub use framebuffer::{DumbBuffer, FramebufferDesc, FramebufferDesc2, FramebufferFlags};
pub use mode::{
    BlobData, ClipRect, DISPLAY_MODE_NAME_LEN, DirtyFlags, DisplayMode, DrmEvent, MAX_DIRTY_CLIPS,
    ModeType, PageFlip, PageFlipFlags, PlaneRequest, SequenceRequest, VblankKind, VblankReply,
    VblankRequest,
};
pub use types::{
    CLIENT_NAME_MAX, CapValue, Capability, ClientCapability, ConnectionState, ConnectorInfo,
    ConnectorType, CrtcState, DRIVER_DATE, DRIVER_DESC, DRIVER_NAME, DUMB_PITCH_ALIGN,
    DisplayFormat, Dpms, DriverVersion, DrmError, DumbLimits, EncoderInfo, EncoderType,
    FormatModifier, KmsMode, MAX_DUMB_BYTES, MAX_DUMB_HANDLES, MAX_DUMB_HEIGHT, MAX_DUMB_PITCH,
    MAX_DUMB_WIDTH, MAX_FRAMEBUFFERS, MOCK_CONNECTOR_ID, MOCK_CRTC_ID, MOCK_ENCODER_ID, MOCK_MAGIC,
    ObjectType, ResourceInfo, SetCrtcRequest, align_up, dumb_pitch,
};
