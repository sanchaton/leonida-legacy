//! The `LEONIDA_*` switches the lowering reads once (and the test hooks of some). A child module
//! of `lower.rs`, which is near the policy's size cap.

/// `LEONIDA_F16_NEAREST=1`: the results of 16-bit float operations (`v_add_f16`,
/// `v_mul_f16`, `v_cvt_f16_f32` ...) are rounded to nearest as the console rounds them
/// ([`super::Lower::f16_nearest`]) instead of as the host's `f32tof16` does (toward zero on NVIDIA:
/// the last place of a result that is not exact is then one lower than the console's).
/// Off by default: it is exact but untried in a game run, and adds instructions to every
/// such operation. The wave sum of 16-bit floats ([`super::Lower::half_sum`]) is always exact.
pub(super) fn f16_nearest_on() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_F16_NEAREST.get() {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_F16_NEAREST").is_some_and(|v| v == "1"))
}

/// `LEONIDA_VMEM_ALIGN4=1`: a dword-or-wider access to title memory or a buffer clears the
/// two low bits of its final byte address, as the console does in DWORD alignment mode (RDNA2
/// ISA 8.1.7; a console in UNALIGNED mode reads a dword at any byte, so the two are told apart
/// by this switch). Off by default: it changes an address computation and is untried in a game
/// run on this fork. Part of the translation; the shader cache keys on it. Reimplemented on
/// this tree's lowering from VIctory-NVIDIA 844200e9.
pub(super) fn vmem_align4() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_VMEM_ALIGN4.get() {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_VMEM_ALIGN4").is_some_and(|v| v == "1"))
}

#[cfg(test)]
thread_local! {
    /// A test's choice for [`f16_nearest_on`], for its thread only.
    pub(in crate::emit) static TEST_F16_NEAREST: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// A test's choice for [`filter_3d_on`], for its thread only.
    pub(in crate::emit) static TEST_FILTER_3D: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// A test's choice for [`vmem_align4`], for its thread only.
    pub(in crate::emit) static TEST_VMEM_ALIGN4: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// `LEONIDA_FILTER_3D=1`: a level-0 sample of a 3D texture with an immediate
/// sampler that filters linearly and clamps (`image_sample_lz`: the colour
/// grading's 33^3 and 64^3 tables in the composite pass) is done in the shader:
/// the eight texels around the point are read as they are (`textureLoad`)
/// and weighted by distance, instead of the card's filtered sample.
/// Off by default: an experiment. In some runs the composite's first table
/// came out unfiltered (each pixel exactly one table entry: posterized light
/// in steps of 0.44 stops, green and magenta fringes where the channels step
/// apart), with every static part right: the root signature's sampler
/// linear, the view a Texture3D of the 33^3 RGBA16F texture, its contents
/// smooth, and the card filtering such a texture in a test program. Reads
/// that bypass the sampler say whether the sampling is what fails.
pub(super) fn filter_3d_on() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_FILTER_3D.get() {
        return on;
    }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_FILTER_3D").is_some_and(|v| v == "1"))
}

/// Whether immediate sampler words filter linearly in both directions
/// (any mip filter) without anisotropy, comparison or min/max reduction,
/// and clamp on all three axes: what [`filter_3d_on`] does by hand.
pub(super) fn linear_clamp_sampler(words: &[u32]) -> bool {
    let Some(&[w0, w1, w2, w3]) = words.get(..4) else {
        return false;
    };
    let s = super::super::sampler::StaticSampler::from_words([w0, w1, w2, w3]);
    s.filter & !1 == 0x14 && s.address == [3, 3, 3]
}

/// Whether LDS atomics in loops go without a meeting of the host waves ([`super::LdsOrder::looped`];
/// `LEONIDA_LDS_LOOP_ATOMICS=0`: they meet, as before 2026-11-27).
pub(super) fn loop_atomics_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_LDS_LOOP_ATOMICS").is_none_or(|v| v != "0"))
}

/// `LEONIDA_WAVE_OWN_BITS=0`: a wave OR where not every lane runs is refused as before
/// ([`super::super::own_bits`]).
pub(super) fn own_bits_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LEONIDA_WAVE_OWN_BITS").is_none_or(|v| v != "0"))
}
