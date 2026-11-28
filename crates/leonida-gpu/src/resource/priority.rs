//! P-11: which host copies the system keeps on the card when the process
//! is over its budget (`docs/notes/2026-11-28-p11-residency.md`). They do
//! not lower the use; they decide what is moved to the PC's memory first.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Residency priorities asked since the start: high and their bytes, low
/// and their bytes, and askings the device refused (for the budget line,
/// `crate::budget`).
pub(crate) static PRIORITIES: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

/// Whether host copies the host renders to or writes, and their twins, ask
/// the system to stay on the card ahead of everything else
/// (`LEONIDA_TARGET_RESIDENCY=1`). The card stands at its budget from the
/// first world frame on, and the system then moves what it likes into the
/// PC's memory, targets drawn every frame included.
fn targets_high() -> bool {
    crate::asked_for!("LEONIDA_TARGET_RESIDENCY")
}

/// Whether host copies of textures the title fills ask to be the first to
/// leave the card (`LEONIDA_FILLED_RESIDENCY_LOW=1`): most are sampled by
/// few draws, and can be made again from title memory.
fn filled_low() -> bool {
    crate::asked_for!("LEONIDA_FILLED_RESIDENCY_LOW")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Priority {
    High,
    Low,
}

/// The priority a host copy asks for: high for one the host writes (with
/// `high`), low for one the title fills (with `low`), else none (the
/// system's normal one).
fn priority(filled: bool, high: bool, low: bool) -> Option<Priority> {
    match filled {
        false if high => Some(Priority::High),
        true if low => Some(Priority::Low),
        _ => None,
    }
}

/// Asks the residency priority [`priority`] gives a host copy just made,
/// for it and its twin's textures. Not for copies made level by level
/// (`crate::tiles`) or placed in a block (`crate::pool`): they have no
/// memory of their own.
pub(super) fn ask(host: &super::HostTexture, twin: Option<&super::Twin>) {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_RESIDENCY_PRIORITY_HIGH, D3D12_RESIDENCY_PRIORITY_LOW, ID3D12Device1, ID3D12Pageable,
    };
    use windows::core::Interface;
    let Some(priority) = priority(host.filled, targets_high(), filled_low()) else {
        return;
    };
    // A placed resource is not pageable: asking for one removes the device.
    if host.tiled.is_some() || crate::pool::pooled(&host.texture) {
        return;
    }
    // Never `host()`: a copy made while the device is created must not make it again.
    let Some(device) = crate::host::host_made().and_then(|h| h.device.cast::<ID3D12Device1>().ok())
    else {
        return;
    };
    let mut objects: Vec<Option<ID3D12Pageable>> = vec![host.texture.cast().ok()];
    let mut bytes = host.bytes;
    if let Some(twin) = twin {
        objects.push(twin.colour.texture.cast().ok());
        bytes += twin.colour.bytes;
        if let Some(plane) = &twin.plane {
            objects.push(plane.texture.cast().ok());
            bytes += plane.bytes;
        }
        if let Some(through) = &twin.through {
            objects.push(through.cast().ok());
            // SAFETY: a live buffer; its width is the bytes it was made with.
            bytes += unsafe { through.GetDesc() }.Width;
        }
    }
    objects.retain(Option::is_some);
    let value = match priority {
        Priority::High => D3D12_RESIDENCY_PRIORITY_HIGH,
        Priority::Low => D3D12_RESIDENCY_PRIORITY_LOW,
    };
    let values = vec![value; objects.len()];
    // SAFETY: as many live pageable objects as priorities, both ours.
    let asked = unsafe {
        device.SetResidencyPriority(objects.len() as u32, objects.as_ptr(), values.as_ptr())
    };
    let at = match (asked.is_ok(), priority) {
        (false, _) => {
            PRIORITIES[4].fetch_add(1, Relaxed);
            return;
        }
        (true, Priority::High) => 0,
        (true, Priority::Low) => 2,
    };
    PRIORITIES[at].fetch_add(1, Relaxed);
    PRIORITIES[at + 1].fetch_add(bytes, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_switched_side_asks_for_a_priority() {
        assert_eq!(priority(false, false, false), None);
        assert_eq!(priority(true, false, false), None);
        assert_eq!(priority(false, true, false), Some(Priority::High));
        assert_eq!(
            priority(true, true, false),
            None,
            "a filled copy keeps the normal priority"
        );
        assert_eq!(priority(true, false, true), Some(Priority::Low));
        assert_eq!(
            priority(false, false, true),
            None,
            "a target never goes low"
        );
        assert_eq!(priority(true, true, true), Some(Priority::Low));
    }
}
