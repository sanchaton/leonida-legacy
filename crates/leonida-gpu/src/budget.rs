//! P-11: one line a second of the card's budget and of what the layer does
//! to stay inside it (`LEONIDA_BUDGET_LOG=1`,
//! `docs/notes/2026-11-28-p11-residency.md`). It reads the counters the
//! other parts keep and changes nothing.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Whether the sweep says the line, at info level, in every build.
fn wanted() -> bool {
    crate::asked_for!("LEONIDA_BUDGET_LOG")
}

/// `used` in tenths of a percent of `budget` (0 without a budget).
fn tenths(used: u64, budget: u64) -> u64 {
    (u128::from(used) * 1000)
        .checked_div(u128::from(budget))
        .unwrap_or(0) as u64
}

/// What each of `now` grew by since the last call, which `before` keeps.
fn per_second<const N: usize>(before: &[AtomicU64; N], now: [u64; N]) -> [u64; N] {
    std::array::from_fn(|i| now[i].saturating_sub(before[i].swap(now[i], Relaxed)))
}

/// From the sweep, once a second: the budget line, if [`wanted`].
pub(crate) fn tick() {
    if !wanted() {
        return;
    }
    let Some(host) = crate::host::host_made() else {
        return;
    };
    let Some([budget, used, _, shared]) = host.video_memory() else {
        return;
    };
    let system = host.video_memory_groups().map_or(budget, |[own, _]| own[0]);
    let cap = crate::host::vram_budget_cap()
        .map_or_else(|| "none".to_owned(), |cap| format!("{} MB", cap >> 20));
    let kinds = crate::resource::KINDS.each_ref().map(|k| k.load(Relaxed));
    let slot = crate::resource::SLOT_EVICT
        .each_ref()
        .map(|k| k.load(Relaxed));
    let evicting = crate::resource::SLOT_STATE[0].load(Relaxed) != 0;
    let p = crate::resource::priority::PRIORITIES
        .each_ref()
        .map(|k| k.load(Relaxed));
    // Let go by the idle sweep and by slot eviction, and their bytes, at the
    // line before.
    static BEFORE: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
    let second = per_second(&BEFORE, [kinds[2], kinds[3], slot[0], slot[1]]);
    let filled = kinds[1];
    let targets = crate::resource::HOST_TEXTURES[1]
        .load(Relaxed)
        .saturating_sub(filled);
    let share = tenths(used, budget);
    tracing::info!(
        "budget: system {} MB, budget {} MB (LEONIDA_VRAM_BUDGET_MB cap {}), in use {} MB \
         ({}.{} %), shared in use {} MB; targets {} MB, kept for targets {} MB; filled copies \
         {} MB; idle sweep let go {} ({} MB) this second, {} ({} MB) in all, made again {}; \
         slot eviction {}, let go {} ({} MB) this second, {} ({} MB) in all, back {} (within \
         2 s {}), given up {}; residency high {} ({} MB), low {} ({} MB), refused {}",
        system >> 20,
        budget >> 20,
        cap,
        used >> 20,
        share / 10,
        share % 10,
        shared >> 20,
        targets >> 20,
        crate::resource::targets_room_kept() >> 20,
        filled >> 20,
        second[0],
        second[1] >> 20,
        kinds[2],
        kinds[3] >> 20,
        kinds[4],
        if evicting { "evicting" } else { "idle" },
        second[2],
        second[3] >> 20,
        slot[0],
        slot[1] >> 20,
        slot[3],
        slot[4],
        slot[6],
        p[0],
        p[1] >> 20,
        p[2],
        p[3] >> 20,
        p[4]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_is_in_tenths_and_safe_without_a_budget() {
        assert_eq!(tenths(6_800, 7_100), 957);
        assert_eq!(tenths(7_100, 7_100), 1_000);
        assert_eq!(tenths(7_500, 7_100), 1_056, "over the budget");
        assert_eq!(tenths(1, 0), 0);
    }

    #[test]
    fn each_second_counts_only_its_growth() {
        let before = [const { AtomicU64::new(0) }; 2];
        assert_eq!(per_second(&before, [5, 100]), [5, 100]);
        assert_eq!(per_second(&before, [7, 100]), [2, 0]);
        assert_eq!(per_second(&before, [7, 90]), [0, 0], "never below zero");
    }
}
