use super::{
    OutputLevel, VolumeSupport, VolumeTarget, coreaudio_uid, decibels_at, decibels_track,
    position_of, volume_target,
};
use crate::audio::AudioError;

use std::ptr::{NonNull, null};

use objc2_core_audio::{
    AudioObjectGetPropertyData, AudioObjectHasProperty, AudioObjectID, AudioObjectPropertyAddress,
    AudioObjectSetPropertyData, kAudioDevicePropertyPreferredChannelsForStereo,
    kAudioDevicePropertyVolumeDecibels, kAudioDevicePropertyVolumeRangeDecibels,
    kAudioDevicePropertyVolumeScalar, kAudioHardwareNoError,
    kAudioHardwarePropertyTranslateUIDToDevice, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectPropertyScopeOutput, kAudioObjectSystemObject,
    kAudioObjectUnknown,
};
use objc2_core_audio_types::AudioValueRange;
use objc2_core_foundation::{CFRetained, CFString};

/// The step reported for a control that has none of its own.
///
/// CoreAudio's volume is continuous on both of the roads below, so there is no smallest move to
/// report. A tenth of a decibel is the resolution the reading is drawn at, and a slider
/// stepping by it therefore never lands on a value the figure beside it rounds away.
const CONTINUOUS_STEP_DB: f32 = 0.1;

/// Where a stereo pair sits on a device that does not name its channels.
const STEREO_PAIR: (u32, u32) = (1, 2);

/// Which property a device's volume is reached through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Domain {
    /// The device reports decibels itself.
    Decibels,
    /// The device reports a position between 0 and 1, and CoreAudio converts it.
    Scalar,
}

/// One property of one element of the output.
fn address(selector: u32, element: u32) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        mSelector: selector,
        mScope: kAudioObjectPropertyScopeOutput,
        mElement: element,
    }
}

/// A status from the HAL as this module's error.
///
/// The selector is reported as the four characters CoreAudio's own documentation names it by,
/// so a status in the log can be looked up rather than only read.
fn outcome(status: i32, selector: u32, act: &str) -> Result<(), AudioError> {
    if status == kAudioHardwareNoError {
        return Ok(());
    }
    let name: String = selector
        .to_be_bytes()
        .iter()
        .map(|b| char::from(*b))
        .collect();
    Err(AudioError::Mixer(format!(
        "could not {act} {name}: status {status}"
    )))
}

/// Whether this element carries this property at all.
///
/// This is the whole of the digital-output question on macOS: an output that hands the volume
/// to something downstream carries no volume property, and says so itself.
#[expect(
    unsafe_code,
    reason = "AudioObjectHasProperty takes the address by pointer and has no safe wrapper"
)]
fn has(device: AudioObjectID, selector: u32, element: u32) -> bool {
    let address = address(selector, element);
    // SAFETY: the pointer is to a live stack local of exactly the struct the signature asks
    // for, and the call reads it once and keeps nothing.
    unsafe { AudioObjectHasProperty(device, NonNull::from(&address)) }
}

/// One property of one element, in the type that selector answers in.
///
/// `value` carries the answer out, and for the two conversion selectors it carries the number
/// to convert in as well: those answer in the buffer they read from.
#[expect(
    unsafe_code,
    reason = "AudioObjectGetPropertyData writes the answer through a raw out-pointer and has no safe wrapper"
)]
fn get<T>(
    device: AudioObjectID,
    selector: u32,
    element: u32,
    value: &mut T,
) -> Result<(), AudioError> {
    let address = address(selector, element);
    let mut size = size_of::<T>() as u32;
    // SAFETY: `value` is a live borrow of exactly the type this selector reports and `size` is
    // its own size; `address` and `size` are live stack locals of the types the signature asks
    // for. The call writes each once and keeps no pointer. No qualifier, because every
    // property reached through here takes none.
    let status = unsafe {
        AudioObjectGetPropertyData(
            device,
            NonNull::from(&address),
            0,
            null(),
            NonNull::from(&mut size),
            NonNull::from(value).cast(),
        )
    };
    outcome(status, selector, "read")
}

/// Writes one property of one element.
#[expect(
    unsafe_code,
    reason = "AudioObjectSetPropertyData takes the value by pointer and has no safe wrapper"
)]
fn put<T>(device: AudioObjectID, selector: u32, element: u32, value: &T) -> Result<(), AudioError> {
    let address = address(selector, element);
    // SAFETY: `value` is a live borrow of exactly the type this selector takes and `size_of`
    // is its size; the call reads it once and keeps neither pointer.
    let status = unsafe {
        AudioObjectSetPropertyData(
            device,
            NonNull::from(&address),
            0,
            null(),
            size_of::<T>() as u32,
            NonNull::from(value).cast(),
        )
    };
    outcome(status, selector, "set")
}

/// The device this UID names, or `None` where nothing on the system answers to it.
///
/// A device unplugged since the identifier was saved is not a failure: the HAL says so with
/// `kAudioObjectUnknown`, and an output that cannot be reached has no level to report.
#[expect(
    unsafe_code,
    reason = "the UID translation reads a CFStringRef qualifier and writes an AudioObjectID through a raw out-pointer, and has no safe wrapper"
)]
fn device_for(uid: &str) -> Result<Option<AudioObjectID>, AudioError> {
    let uid = CFString::from_str(uid);
    // The qualifier is the CFStringRef itself, so what the call reads is a buffer holding that
    // pointer rather than the string's own bytes.
    let uid_ref: NonNull<CFString> = CFRetained::as_ptr(&uid);
    let address = AudioObjectPropertyAddress {
        mSelector: kAudioHardwarePropertyTranslateUIDToDevice,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    };
    let mut device = kAudioObjectUnknown;
    let mut size = size_of::<AudioObjectID>() as u32;
    // SAFETY: `uid_ref` points into `uid`, which outlives the call, and the qualifier size is
    // that pointer's own; `address`, `size` and `device` are live stack locals of the types the
    // signature asks for. The call writes `device` once and keeps nothing.
    let status = unsafe {
        AudioObjectGetPropertyData(
            kAudioObjectSystemObject.cast_unsigned(),
            NonNull::from(&address),
            size_of::<NonNull<CFString>>() as u32,
            std::ptr::from_ref(&uid_ref).cast(),
            NonNull::from(&mut size),
            NonNull::from(&mut device).cast(),
        )
    };
    outcome(status, kAudioHardwarePropertyTranslateUIDToDevice, "reach")?;
    Ok((device != kAudioObjectUnknown).then_some(device))
}

/// The two elements this device calls its stereo pair.
fn stereo_pair(device: AudioObjectID) -> (u32, u32) {
    let mut pair = [STEREO_PAIR.0, STEREO_PAIR.1];
    match get(
        device,
        kAudioDevicePropertyPreferredChannelsForStereo,
        kAudioObjectPropertyElementMain,
        &mut pair,
    ) {
        Ok(()) => (pair[0], pair[1]),
        Err(_) => STEREO_PAIR,
    }
}

/// Which elements carry this selector's volume.
fn support(device: AudioObjectID, selector: u32) -> VolumeSupport {
    let pair = stereo_pair(device);
    VolumeSupport {
        main: has(device, selector, kAudioObjectPropertyElementMain),
        left: has(device, selector, pair.0),
        right: has(device, selector, pair.1),
        pair,
    }
}

/// How this device's level is reached, or `None` where it has none.
///
/// **Decibels before the position**, because a device reporting decibels reports the gain it is
/// applying, where a position is only a place on a range. A device offering nothing but a
/// position takes the second road rather than being refused: saying an output has no level
/// where it has one is the answer nobody can tell from an HDMI output.
///
/// **A decibel property that does not track the control is not one.** The check costs three
/// reads on a page load, and what it buys is that a device whose decibels are stuck at unity is
/// read through its position instead of being reported as wide open.
fn resolve(device: AudioObjectID) -> Option<(Domain, VolumeTarget)> {
    if let Some(target) = volume_target(&support(device, kAudioDevicePropertyVolumeDecibels))
        && reports_decibels(device, target)
    {
        return Some((Domain::Decibels, target));
    }
    volume_target(&support(device, kAudioDevicePropertyVolumeScalar))
        .map(|target| (Domain::Scalar, target))
}

/// Whether this device answers its decibel property with its own level.
///
/// A device with no position to compare against is taken at its word: what this catches is a
/// device that answers both and disagrees with itself.
fn reports_decibels(device: AudioObjectID, target: VolumeTarget) -> bool {
    let (element, _) = elements_of(target);
    let mut db = 0.0f32;
    let Ok(range) = decibel_range(device, element) else {
        return false;
    };
    if get(device, kAudioDevicePropertyVolumeDecibels, element, &mut db).is_err() {
        return false;
    }
    let mut scalar = 0.0f32;
    if get(
        device,
        kAudioDevicePropertyVolumeScalar,
        element,
        &mut scalar,
    )
    .is_err()
    {
        return true;
    }
    decibels_track(db, range.1, scalar)
}

/// The quietest and loudest this element goes.
fn decibel_range(device: AudioObjectID, element: u32) -> Result<(f32, f32), AudioError> {
    let mut range = AudioValueRange {
        mMinimum: 0.0,
        mMaximum: 0.0,
    };
    get(
        device,
        kAudioDevicePropertyVolumeRangeDecibels,
        element,
        &mut range,
    )?;
    Ok((range.mMinimum as f32, range.mMaximum as f32))
}

/// The element to read, and the second one to write where a pair governs.
fn elements_of(target: VolumeTarget) -> (u32, Option<u32>) {
    match target {
        VolumeTarget::Main => (kAudioObjectPropertyElementMain, None),
        VolumeTarget::Pair(left, right) => (left, Some(right)),
    }
}

/// What this device reports now.
///
/// A pair is reported by its left, which is what every mixer drawing one slider does and what
/// the ALSA half above reports for a stereo control.
fn level_of(
    device: AudioObjectID,
    domain: Domain,
    target: VolumeTarget,
) -> Result<Option<OutputLevel>, AudioError> {
    let (element, _) = elements_of(target);
    let (db_min, db_max) = decibel_range(device, element)?;
    let db = match domain {
        Domain::Decibels => {
            let mut db = 0.0f32;
            get(device, kAudioDevicePropertyVolumeDecibels, element, &mut db)?;
            db
        }
        Domain::Scalar => {
            let mut scalar = 0.0f32;
            get(
                device,
                kAudioDevicePropertyVolumeScalar,
                element,
                &mut scalar,
            )?;
            decibels_at(scalar, db_min, db_max)
        }
    };
    let level = OutputLevel {
        db,
        db_min,
        db_max,
        step_db: CONTINUOUS_STEP_DB,
    };
    // **A range nothing can draw is no level.** A device is free to answer that silence has no
    // decibel value, and a floor of minus infinity would reach a page as a position on a slider
    // rather than as the sentence an output with no level gets.
    Ok(drawable(level))
}

/// The level where its own range can be drawn and moved within.
fn drawable(level: OutputLevel) -> Option<OutputLevel> {
    let sound = level.db.is_finite() && level.db_min.is_finite() && level.db_max.is_finite();
    (sound && level.db_min < level.db_max).then_some(level)
}

pub(super) fn read(id: &str) -> Result<Option<OutputLevel>, AudioError> {
    let Some(uid) = coreaudio_uid(id) else {
        return Ok(None);
    };
    let Some(device) = device_for(uid)? else {
        return Ok(None);
    };
    let Some((domain, target)) = resolve(device) else {
        return Ok(None);
    };
    level_of(device, domain, target)
}

pub(super) fn set(id: &str, db: f32) -> Result<Option<OutputLevel>, AudioError> {
    let Some(uid) = coreaudio_uid(id) else {
        return Ok(None);
    };
    let Some(device) = device_for(uid)? else {
        return Ok(None);
    };
    let Some((domain, target)) = resolve(device) else {
        return Ok(None);
    };
    let Some(current) = level_of(device, domain, target)? else {
        return Ok(None);
    };
    let wanted = db.clamp(current.db_min, current.db_max);
    let (first, second) = elements_of(target);
    for element in std::iter::once(first).chain(second) {
        match domain {
            Domain::Decibels => {
                put(device, kAudioDevicePropertyVolumeDecibels, element, &wanted)?;
            }
            Domain::Scalar => {
                let scalar = position_of(wanted, current.db_min, current.db_max);
                put(device, kAudioDevicePropertyVolumeScalar, element, &scalar)?;
            }
        }
    }
    // **The road is chosen again, because the device has moved.** Which one a device is on is
    // read out of what it answers now, and an output sitting at the top of its range answers
    // the same on both: a stuck decibel property is only visible once the control is below
    // unity. So a write from full scale is made through the road that looked right and read
    // back through the road that is.
    let Some((domain, target)) = resolve(device) else {
        return Ok(None);
    };
    // What comes back is what the hardware reports rather than what was asked for, which is the
    // rule `OutputLevel::db` states and the other two backends follow.
    level_of(device, domain, target)
}
