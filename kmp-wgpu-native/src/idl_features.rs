//! WebGPU GPUFeatureName list + wgpu native extension features (ADR 0011).
//!
//! Kept in sync with `docs/idl/webgpu.idl` enum GPUFeatureName plus the extra
//! native extension names declared by the Kotlin generator.

/// WebGPU 1.0 GPUFeatureName values (order follows the IDL snapshot).
pub const WEBGPU_FEATURE_NAMES: &[&str] = &[
    "core-features-and-limits",
    "depth-clip-control",
    "depth32float-stencil8",
    "texture-compression-bc",
    "texture-compression-bc-sliced-3d",
    "texture-compression-etc2",
    "texture-compression-astc",
    "texture-compression-astc-sliced-3d",
    "timestamp-query",
    "indirect-first-instance",
    "shader-f16",
    "rg11b10ufloat-renderable",
    "bgra8unorm-storage",
    "float32-filterable",
    "float32-blendable",
    "clip-distances",
    "dual-source-blending",
    "subgroups",
    "texture-formats-tier1",
    "texture-formats-tier2",
    "primitive-index",
    "texture-component-swizzle",
    "subgroup-size-control",
    "texture-compression-unaligned",
    "atomic-vec2u-min-max",
];

/// Native-only wgpu extensions exposed alongside GPUFeatureName (ADR 0011).
pub const NATIVE_EXTENSION_FEATURE_NAMES: &[&str] = &[
    "wgpu-timestamp-query-inside-encoders",
    "timestamp-query-inside-passes",
    "pipeline-statistics-query",
    "multiview",
    "immediates",
];

/// Whether a feature name is known to this registry (either table above).
pub fn is_known_feature_name(name: &str) -> bool {
    WEBGPU_FEATURE_NAMES.contains(&name) || NATIVE_EXTENSION_FEATURE_NAMES.contains(&name)
}

/// Map an IDL feature name to the corresponding wgpu feature flag, if wgpu 30 has one.
///
/// `core-features-and-limits` has no wgpu flag: it is a WebGPU capability marker that
/// reports whether the adapter implements WebGPU core features/limits; wgpu always
/// implements the core model, so it is handled as an always-present marker.
pub fn wgpu_feature_for_name(name: &str) -> Option<wgpu::Features> {
    if name == "core-features-and-limits" {
        return None;
    }
    // wgpu-types implements FromStr for Features with WebGPU kebab-case names.
    name.parse::<wgpu::Features>().ok()
}

/// Whether the given feature set satisfies an IDL feature name.
///
/// Unknown names and names wgpu 30 does not implement report `false` honestly.
pub fn feature_supported(features: wgpu::Features, name: &str) -> bool {
    if name == "core-features-and-limits" {
        return true;
    }
    wgpu_feature_for_name(name)
        .map(|f| features.contains(f))
        .unwrap_or(false)
}

/// Features the adapter reports as available, as IDL feature names.
pub fn available_feature_names(adapter_features: wgpu::Features) -> Vec<String> {
    WEBGPU_FEATURE_NAMES
        .iter()
        .chain(NATIVE_EXTENSION_FEATURE_NAMES.iter())
        .filter(|n| feature_supported(adapter_features, n))
        .map(|n| n.to_string())
        .collect()
}

/// Resolve a list of requested IDL feature names into wgpu Features.
///
/// Returns an error naming the first unsupported/unknown feature.
pub fn resolve_required_features(
    adapter_features: wgpu::Features,
    names: &[String],
) -> Result<wgpu::Features, String> {
    let mut out = wgpu::Features::empty();
    for name in names {
        if !is_known_feature_name(name) {
            return Err(format!("required feature not supported: {name}"));
        }
        if name == "core-features-and-limits" {
            continue;
        }
        match wgpu_feature_for_name(name) {
            Some(f) if adapter_features.contains(f) => out |= f,
            _ => return Err(format!("required feature not supported: {name}")),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_cover_webgpu_names_and_extensions() {
        assert_eq!(WEBGPU_FEATURE_NAMES.len(), 25);
        assert_eq!(NATIVE_EXTENSION_FEATURE_NAMES.len(), 5);
        assert!(is_known_feature_name("timestamp-query"));
        assert!(is_known_feature_name("wgpu-timestamp-query-inside-encoders"));
        assert!(!is_known_feature_name("not-a-feature"));
    }

    #[test]
    fn core_marker_is_always_supported() {
        assert!(feature_supported(wgpu::Features::empty(), "core-features-and-limits"));
        assert_eq!(available_feature_names(wgpu::Features::empty()), vec!["core-features-and-limits".to_string()]);
    }

    #[test]
    fn unknown_and_missing_features_fail_honestly() {
        let feats = wgpu::Features::TIMESTAMP_QUERY;
        assert!(feature_supported(feats, "timestamp-query"));
        assert!(!feature_supported(feats, "texture-format-p010-typo"));
        let err = resolve_required_features(feats, &["bgra8unorm-storage".to_string()]).unwrap_err();
        assert!(err.contains("bgra8unorm-storage"));
        let ok = resolve_required_features(feats, &["timestamp-query".to_string()]).unwrap();
        assert_eq!(ok, wgpu::Features::TIMESTAMP_QUERY);
    }
}
