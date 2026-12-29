//! Neutral DRM/KMS display model and device contract.
//!
//! This module defines the display objects (modes, connectors, CRTCs, planes,
//! framebuffers, sync objects and events), the [`DrmDevice`] trait and the
//! host-testable [`MockDrm`]. Linux ioctl numbers, `drm_*` uAPI structures and
//! Linux-only constants live in the `abi-linux` personality; the ABI layer
//! translates them into these typed calls.

pub mod mock;
pub mod model;

pub use mock::{MockDrm, ScanoutInfo};
pub use model::*;

/// Device operations implemented by drivers and by [`MockDrm`].
///
/// Array-taking methods copy up to the destination length and report total
/// counts, which lets the ABI layer implement the usual two-call pattern.
pub trait DrmDevice {
    /// Driver identity.
    fn version(&self) -> DriverVersion {
        DriverVersion::KAVRION
    }

    /// Query one capability.
    fn get_cap(&self, _capability: Capability) -> Result<CapValue, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Acquire DRM master. Root/permission checks belong to the ABI layer.
    fn set_master(&mut self) -> Result<(), DrmError> {
        Ok(())
    }

    /// Drop DRM master.
    fn drop_master(&mut self) -> Result<(), DrmError> {
        Ok(())
    }

    /// Per-file auth magic.
    fn get_magic(&self) -> u32 {
        0
    }

    /// Authenticate another client with `magic`.
    fn auth_magic(&mut self, _magic: u32) -> Result<(), DrmError> {
        Ok(())
    }

    /// Dumb-buffer limits reported by resource enumeration.
    fn dumb_limits(&self) -> DumbLimits {
        DumbLimits::default()
    }

    /// Enumerate framebuffers, CRTCs, connectors and encoders.
    fn get_resources(
        &self,
        _fbs: &mut [u32],
        _crtcs: &mut [u32],
        _connectors: &mut [u32],
        _encoders: &mut [u32],
    ) -> ResourceInfo {
        ResourceInfo::default()
    }

    /// Query one CRTC.
    fn get_crtc(&self, _crtc_id: u32) -> Result<CrtcState, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Query one encoder.
    fn get_encoder(&self, _encoder_id: u32) -> Result<EncoderInfo, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Query one connector and its encoders/modes.
    fn get_connector(
        &self,
        _connector_id: u32,
        _encoders: &mut [u32],
        _modes: &mut [DisplayMode],
    ) -> Result<ConnectorInfo, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Allocate a dumb buffer.
    fn create_dumb(&mut self, request: DumbBuffer) -> Result<DumbBuffer, DrmError>;

    /// Return the mmap offset for a dumb-buffer handle.
    fn map_dumb(&mut self, handle: u32) -> Result<u64, DrmError>;

    /// Destroy a dumb-buffer handle.
    fn destroy_dumb(&mut self, _handle: u32) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Add an extended framebuffer; returns its id.
    fn add_fb2(&mut self, _request: FramebufferDesc2) -> Result<u32, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Query an extended framebuffer.
    fn get_fb2(&self, _fb_id: u32) -> Result<FramebufferDesc2, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Add a legacy framebuffer; returns its id.
    fn add_fb(&mut self, _request: FramebufferDesc) -> Result<u32, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Query a legacy framebuffer.
    fn get_fb(&self, _fb_id: u32) -> Result<FramebufferDesc, DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Remove a framebuffer; fails with `Busy` while it is in scanout.
    fn remove_fb(&mut self, _fb_id: u32) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Program a CRTC.
    fn set_crtc(&mut self, _request: &SetCrtcRequest<'_>) -> Result<(), DrmError> {
        Err(DrmError::NotSupported)
    }

    /// Apply a page flip (synchronous in the software backends).
    fn page_flip(&mut self, _flip: PageFlip) -> Result<(), DrmError>;

    /// Wait for a vblank sequence.
    fn wait_vblank(&mut self, _request: VblankRequest) -> Result<VblankReply, DrmError> {
        Err(DrmError::NotSupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_alignment_helpers() {
        assert_eq!(align_up(0, 64), Some(0));
        assert_eq!(align_up(1, 64), Some(64));
        assert_eq!(align_up(64, 64), Some(64));
        assert_eq!(align_up(65, 64), Some(128));
        assert_eq!(align_up(64, 0), None);
        assert_eq!(align_up(u32::MAX, 64), None);

        assert_eq!(dumb_pitch(1), Some(64));
        assert_eq!(dumb_pitch(16), Some(64));
        assert_eq!(dumb_pitch(17), Some(128));
        assert_eq!(dumb_pitch(1024), Some(4096));
        assert_eq!(dumb_pitch(4096), Some(MAX_DUMB_PITCH));
        assert_eq!(dumb_pitch(u32::MAX), None);
    }

    #[test]
    fn kms_mode_converts_from_mode_info() {
        let info = DisplayMode::new(1280, 720, 60);
        let mode = KmsMode::from(info);
        assert_eq!(mode, KmsMode::new(1280, 720, 60));
        let rebuilt = DisplayMode::from(mode);
        assert_eq!(rebuilt.geometry(), (1280, 720, 60));
        assert_eq!(rebuilt.name_bytes(), b"1280x720");
        assert!(rebuilt.mode_type.contains(ModeType::PREFERRED));
        assert!(rebuilt.mode_type.contains(ModeType::DRIVER));
    }

    #[test]
    fn page_flip_constructor_defaults_flags_to_zero() {
        let flip = PageFlip::new(MOCK_CRTC_ID, 7, 0x42);
        assert_eq!(flip.crtc_id, MOCK_CRTC_ID);
        assert_eq!(flip.fb_id, 7);
        assert_eq!(flip.flags, PageFlipFlags::EMPTY);
        assert_eq!(flip.user_data, 0x42);
    }

    #[test]
    fn driver_and_dumb_limits_are_consistent() {
        let version = DriverVersion::default();
        assert_eq!(version, DriverVersion::KAVRION);
        assert!(!version.name.is_empty());
        let limits = DumbLimits::default();
        assert_eq!(limits.max_pitch, MAX_DUMB_WIDTH * 4);
        assert_eq!(limits.max_handles, MAX_DUMB_HANDLES);
    }
}
