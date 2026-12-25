//! What a pipeline's static samplers add to its blob's name, and the level
//! they filter at on the host (`SUSPECT_ANISOTROPY`).

use suspect_shader::emit::StaticSampler;

/// What the name of a blob takes besides its root signature. Empty without
/// samplers that `SUSPECT_ANISOTROPY` changes.
pub(crate) fn places(samplers: &[StaticSampler]) -> Vec<u8> {
    raised_tag(samplers, crate::sampler::anisotropy_floor())
}

/// The anisotropic filters (`D3D12_FILTER_ANISOTROPIC` 0x55 and its
/// comparison, minimum and maximum forms).
fn anisotropic(filter: u32) -> bool {
    filter & 0x7f == 0x55
}

/// The level a static sampler filters at on the host (`SUSPECT_ANISOTROPY`
/// raises the anisotropic ones).
pub(crate) fn host_anisotropy(filter: u32, level: u32) -> u32 {
    crate::sampler::raised(level, anisotropic(filter), crate::sampler::anisotropy_floor())
}

/// What a blob's name takes when `SUSPECT_ANISOTROPY` changes one of its
/// pipeline's samplers: such a pipeline has another root signature, so its
/// saved blob is another file, and the blobs saved without the switch stay
/// good for a start without it. Empty when nothing changes.
fn raised_tag(samplers: &[StaticSampler], floor: Option<u32>) -> Vec<u8> {
    let changed = samplers
        .iter()
        .any(|s| crate::sampler::raised(s.max_anisotropy, anisotropic(s.filter), floor) != s.max_anisotropy);
    match floor {
        Some(n) if changed => [b"anisotropy at least".as_slice(), &n.to_le_bytes()].concat(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sampler(filter: u32, max_anisotropy: u32) -> StaticSampler {
        StaticSampler {
            filter,
            address: [3; 3],
            mip_lod_bias: 0.0,
            max_anisotropy,
            comparison: 1,
            border: 0,
            min_lod: 0.0,
            max_lod: 12.0,
        }
    }

    #[test]
    fn a_raised_sampler_names_another_blob_and_an_unchanged_one_does_not() {
        // The title's own: anisotropic at 2, 4 and 8, and trilinear.
        let [two, four, eight] = [2, 4, 8].map(|level| move || sampler(0x55, level));
        let linear = || sampler(0x15, 1);
        assert!(raised_tag(&[four(), linear()], None).is_empty());
        assert!(raised_tag(&[linear()], Some(16)).is_empty());
        let tag = raised_tag(&[linear(), four()], Some(16));
        assert!(!tag.is_empty() && tag != raised_tag(&[four()], Some(8)));
        assert!(raised_tag(&[four()], Some(4)).is_empty());
        assert!(raised_tag(&[eight()], Some(8)).is_empty());
        assert!(!raised_tag(&[two()], Some(4)).is_empty());
        assert!(raised_tag(&[], Some(16)).is_empty());
    }
}
