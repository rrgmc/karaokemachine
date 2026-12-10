use super::OutputLevel;
use crate::audio::AudioError;

/// Nothing to ask, so nothing is reported and nothing fails.
///
/// The same signature as the two real ones, so the callers above are not `cfg`-split. What
/// keeps this from looking like a device with no level is [`super::supported`], which the host
/// reads to decide whether to offer the control at all.
pub(super) fn read(_id: &str) -> Result<Option<OutputLevel>, AudioError> {
    Ok(None)
}

pub(super) fn set(_id: &str, _db: f32) -> Result<Option<OutputLevel>, AudioError> {
    Ok(None)
}
