use super::OutputLevel;
use crate::apartment::Mta;
use crate::audio::AudioError;

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::HSTRING;

/// WASAPI's endpoint volume is a scalar, and the dB range is reported separately.
///
/// **This is the volume Windows itself shows for the endpoint**, so moving it moves the level
/// for every application playing to that device rather than for this one alone. That is what a
/// box under a television wants and what a laptop has to be told, which the owner's page does.
#[expect(
    unsafe_code,
    reason = "three COM calls with no safe wrapper: CoCreateInstance, IMMDeviceEnumerator::GetDevice and IMMDevice::Activate"
)]
fn endpoint(id: &str) -> Result<Option<IAudioEndpointVolume>, AudioError> {
    // cpal renders a WASAPI id as `wasapi:<endpoint id>`, and the endpoint id is what
    // `IMMDeviceEnumerator::GetDevice` takes.
    let Some((host, endpoint_id)) = id.split_once(':') else {
        return Ok(None);
    };
    if host != "wasapi" {
        return Ok(None);
    }
    // SAFETY: COM is initialised on this thread by the `Com` guard the callers hold. Each call
    // takes borrowed values that outlive it and returns a refcounted interface the `windows`
    // crate releases on drop; none takes a pointer this code allocated.
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|error| AudioError::Mixer(format!("no device enumerator: {error}")))?;
        let device = enumerator
            .GetDevice(&HSTRING::from(endpoint_id))
            .map_err(|error| AudioError::Mixer(format!("no such endpoint: {error}")))?;
        let volume: IAudioEndpointVolume = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|error| AudioError::Mixer(format!("no endpoint volume: {error}")))?;
        Ok(Some(volume))
    }
}

/// Holds COM initialised for the length of one call.
///
/// Initialised per call rather than once for the process: this is reached from a blocking pool
/// whose threads are not this crate's to set up, and `RPC_E_CHANGED_MODE` on a thread somebody
/// else already initialised is not an error worth failing over. Every interface the call
/// obtains is dropped before it returns, and so before the guard.
fn com() -> Mta {
    Mta::enter()
}

#[expect(
    unsafe_code,
    reason = "IAudioEndpointVolume's getters are unsafe and GetVolumeRange writes through three out-parameters"
)]
fn level_of(volume: &IAudioEndpointVolume) -> Result<OutputLevel, AudioError> {
    let (mut db_min, mut db_max, mut step_db) = (0.0f32, 0.0f32, 0.0f32);
    // SAFETY: the three pointers are to live stack locals of exactly the `f32` the signature
    // asks for, and the call writes each once and keeps none.
    unsafe {
        let db = volume
            .GetMasterVolumeLevel()
            .map_err(|error| AudioError::Mixer(format!("could not read the level: {error}")))?;
        volume
            .GetVolumeRange(&mut db_min, &mut db_max, &mut step_db)
            .map_err(|error| AudioError::Mixer(format!("no level range: {error}")))?;
        Ok(OutputLevel {
            db,
            db_min,
            db_max,
            step_db,
        })
    }
}

pub(super) fn read(id: &str) -> Result<Option<OutputLevel>, AudioError> {
    let _com = com();
    let Some(volume) = endpoint(id)? else {
        return Ok(None);
    };
    level_of(&volume).map(Some)
}

#[expect(
    unsafe_code,
    reason = "IAudioEndpointVolume::SetMasterVolumeLevel has no safe wrapper"
)]
pub(super) fn set(id: &str, db: f32) -> Result<Option<OutputLevel>, AudioError> {
    let _com = com();
    let Some(volume) = endpoint(id)? else {
        return Ok(None);
    };
    let current = level_of(&volume)?;
    let wanted = db.clamp(current.db_min, current.db_max);
    // SAFETY: `wanted` is a plain f32 already clamped into the range the endpoint reported, and
    // the null context means "no originating event", which is what a caller with no session to
    // exclude passes.
    unsafe {
        volume
            .SetMasterVolumeLevel(wanted, std::ptr::null())
            .map_err(|error| AudioError::Mixer(format!("could not set the level: {error}")))?;
    }
    level_of(&volume).map(Some)
}
