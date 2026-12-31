//! IDL string/enum → wgpu 30 converters (ADR 0011).
//!
//! All unknown values return an `Err` naming the offending IDL value (honest failure).

pub fn err_bad(kind: &str, value: &str) -> String {
    format!("unsupported {kind}: {value}")
}

pub fn texture_format(name: &str) -> Result<wgpu::TextureFormat, String> {
    use wgpu::TextureFormat as F;
    let f = match name {
        "r8unorm" => F::R8Unorm,
        "r8snorm" => F::R8Snorm,
        "r8uint" => F::R8Uint,
        "r8sint" => F::R8Sint,
        "r16unorm" => F::R16Unorm,
        "r16snorm" => F::R16Snorm,
        "r16uint" => F::R16Uint,
        "r16sint" => F::R16Sint,
        "r16float" => F::R16Float,
        "rg8unorm" => F::Rg8Unorm,
        "rg8snorm" => F::Rg8Snorm,
        "rg8uint" => F::Rg8Uint,
        "rg8sint" => F::Rg8Sint,
        "r32uint" => F::R32Uint,
        "r32sint" => F::R32Sint,
        "r32float" => F::R32Float,
        "rg16unorm" => F::Rg16Unorm,
        "rg16snorm" => F::Rg16Snorm,
        "rg16uint" => F::Rg16Uint,
        "rg16sint" => F::Rg16Sint,
        "rg16float" => F::Rg16Float,
        "rgba8unorm" => F::Rgba8Unorm,
        "rgba8unorm-srgb" => F::Rgba8UnormSrgb,
        "rgba8snorm" => F::Rgba8Snorm,
        "rgba8uint" => F::Rgba8Uint,
        "rgba8sint" => F::Rgba8Sint,
        "bgra8unorm" => F::Bgra8Unorm,
        "bgra8unorm-srgb" => F::Bgra8UnormSrgb,
        "rgb9e5ufloat" => F::Rgb9e5Ufloat,
        "rgb10a2uint" => F::Rgb10a2Uint,
        "rgb10a2unorm" => F::Rgb10a2Unorm,
        "rg11b10ufloat" => F::Rg11b10Ufloat,
        "rg32uint" => F::Rg32Uint,
        "rg32sint" => F::Rg32Sint,
        "rg32float" => F::Rg32Float,
        "rgba16unorm" => F::Rgba16Unorm,
        "rgba16snorm" => F::Rgba16Snorm,
        "rgba16uint" => F::Rgba16Uint,
        "rgba16sint" => F::Rgba16Sint,
        "rgba16float" => F::Rgba16Float,
        "rgba32uint" => F::Rgba32Uint,
        "rgba32sint" => F::Rgba32Sint,
        "rgba32float" => F::Rgba32Float,
        "stencil8" => F::Stencil8,
        "depth16unorm" => F::Depth16Unorm,
        "depth24plus" => F::Depth24Plus,
        "depth24plus-stencil8" => F::Depth24PlusStencil8,
        "depth32float" => F::Depth32Float,
        "depth32float-stencil8" => F::Depth32FloatStencil8,
        "bc1-rgba-unorm" => F::Bc1RgbaUnorm,
        "bc1-rgba-unorm-srgb" => F::Bc1RgbaUnormSrgb,
        "bc2-rgba-unorm" => F::Bc2RgbaUnorm,
        "bc2-rgba-unorm-srgb" => F::Bc2RgbaUnormSrgb,
        "bc3-rgba-unorm" => F::Bc3RgbaUnorm,
        "bc3-rgba-unorm-srgb" => F::Bc3RgbaUnormSrgb,
        "bc4-r-unorm" => F::Bc4RUnorm,
        "bc4-r-snorm" => F::Bc4RSnorm,
        "bc5-rg-unorm" => F::Bc5RgUnorm,
        "bc5-rg-snorm" => F::Bc5RgSnorm,
        "bc6h-rgb-ufloat" => F::Bc6hRgbUfloat,
        "bc6h-rgb-float" => F::Bc6hRgbFloat,
        "bc7-rgba-unorm" => F::Bc7RgbaUnorm,
        "bc7-rgba-unorm-srgb" => F::Bc7RgbaUnormSrgb,
        "etc2-rgb8unorm" => F::Etc2Rgb8Unorm,
        "etc2-rgb8unorm-srgb" => F::Etc2Rgb8UnormSrgb,
        "etc2-rgb8a1unorm" => F::Etc2Rgb8A1Unorm,
        "etc2-rgb8a1unorm-srgb" => F::Etc2Rgb8A1UnormSrgb,
        "etc2-rgba8unorm" => F::Etc2Rgba8Unorm,
        "etc2-rgba8unorm-srgb" => F::Etc2Rgba8UnormSrgb,
        "eac-r11unorm" => F::EacR11Unorm,
        "eac-r11snorm" => F::EacR11Snorm,
        "eac-rg11unorm" => F::EacRg11Unorm,
        "eac-rg11snorm" => F::EacRg11Snorm,
        _ => {
            if let Some(rest) = name.strip_prefix("astc-") {
                use wgpu::{AstcBlock as B, AstcChannel as C};
                let (dims, srgb) = if let Some(d) = rest.strip_suffix("-srgb") {
                    (d, true)
                } else {
                    (rest, false)
                };
                let dims = dims.strip_suffix("-unorm").unwrap_or(dims);
                let block = match dims {
                    "4x4" => B::B4x4,
                    "5x4" => B::B5x4,
                    "5x5" => B::B5x5,
                    "6x5" => B::B6x5,
                    "6x6" => B::B6x6,
                    "8x5" => B::B8x5,
                    "8x6" => B::B8x6,
                    "8x8" => B::B8x8,
                    "10x5" => B::B10x5,
                    "10x6" => B::B10x6,
                    "10x8" => B::B10x8,
                    "10x10" => B::B10x10,
                    "12x10" => B::B12x10,
                    "12x12" => B::B12x12,
                    _ => return Err(err_bad("texture format", name)),
                };
                return Ok(F::Astc {
                    block,
                    channel: if srgb { C::UnormSrgb } else { C::Unorm },
                });
            }
            return Err(err_bad("texture format", name));
        }
    };
    Ok(f)
}

pub fn vertex_format(name: &str) -> Result<wgpu::VertexFormat, String> {
    use wgpu::VertexFormat as V;
    Ok(match name {
        "uint8" => V::Uint8,
        "uint8x2" => V::Uint8x2,
        "uint8x4" => V::Uint8x4,
        "sint8" => V::Sint8,
        "sint8x2" => V::Sint8x2,
        "sint8x4" => V::Sint8x4,
        "unorm8" => V::Unorm8,
        "unorm8x2" => V::Unorm8x2,
        "unorm8x4" => V::Unorm8x4,
        "snorm8" => V::Snorm8,
        "snorm8x2" => V::Snorm8x2,
        "snorm8x4" => V::Snorm8x4,
        "uint16" => V::Uint16,
        "uint16x2" => V::Uint16x2,
        "uint16x4" => V::Uint16x4,
        "sint16" => V::Sint16,
        "sint16x2" => V::Sint16x2,
        "sint16x4" => V::Sint16x4,
        "unorm16" => V::Unorm16,
        "unorm16x2" => V::Unorm16x2,
        "unorm16x4" => V::Unorm16x4,
        "snorm16" => V::Snorm16,
        "snorm16x2" => V::Snorm16x2,
        "snorm16x4" => V::Snorm16x4,
        "float16" => V::Float16,
        "float16x2" => V::Float16x2,
        "float16x4" => V::Float16x4,
        "float32" => V::Float32,
        "float32x2" => V::Float32x2,
        "float32x3" => V::Float32x3,
        "float32x4" => V::Float32x4,
        "uint32" => V::Uint32,
        "uint32x2" => V::Uint32x2,
        "uint32x3" => V::Uint32x3,
        "uint32x4" => V::Uint32x4,
        "sint32" => V::Sint32,
        "sint32x2" => V::Sint32x2,
        "sint32x3" => V::Sint32x3,
        "sint32x4" => V::Sint32x4,
        "unorm10-10-10-2" => V::Unorm10_10_10_2,
        "unorm8x4-bgra" => V::Unorm8x4Bgra,
        _ => return Err(err_bad("vertex format", name)),
    })
}

pub fn address_mode(v: &str) -> Result<wgpu::AddressMode, String> {
    Ok(match v {
        "clamp-to-edge" => wgpu::AddressMode::ClampToEdge,
        "repeat" => wgpu::AddressMode::Repeat,
        "mirror-repeat" => wgpu::AddressMode::MirrorRepeat,
        _ => return Err(err_bad("address mode", v)),
    })
}

pub fn filter_mode(v: &str) -> Result<wgpu::FilterMode, String> {
    Ok(match v {
        "nearest" => wgpu::FilterMode::Nearest,
        "linear" => wgpu::FilterMode::Linear,
        _ => return Err(err_bad("filter mode", v)),
    })
}

pub fn mipmap_filter_mode(v: &str) -> Result<wgpu::MipmapFilterMode, String> {
    Ok(match v {
        "nearest" => wgpu::MipmapFilterMode::Nearest,
        "linear" => wgpu::MipmapFilterMode::Linear,
        _ => return Err(err_bad("mipmap filter mode", v)),
    })
}

pub fn compare_function(v: &str) -> Result<wgpu::CompareFunction, String> {
    Ok(match v {
        "never" => wgpu::CompareFunction::Never,
        "less" => wgpu::CompareFunction::Less,
        "equal" => wgpu::CompareFunction::Equal,
        "less-equal" => wgpu::CompareFunction::LessEqual,
        "greater" => wgpu::CompareFunction::Greater,
        "not-equal" => wgpu::CompareFunction::NotEqual,
        "greater-equal" => wgpu::CompareFunction::GreaterEqual,
        "always" => wgpu::CompareFunction::Always,
        _ => return Err(err_bad("compare function", v)),
    })
}

pub fn primitive_topology(v: &str) -> Result<wgpu::PrimitiveTopology, String> {
    Ok(match v {
        "point-list" => wgpu::PrimitiveTopology::PointList,
        "line-list" => wgpu::PrimitiveTopology::LineList,
        "line-strip" => wgpu::PrimitiveTopology::LineStrip,
        "triangle-list" => wgpu::PrimitiveTopology::TriangleList,
        "triangle-strip" => wgpu::PrimitiveTopology::TriangleStrip,
        _ => return Err(err_bad("primitive topology", v)),
    })
}

pub fn front_face(v: &str) -> Result<wgpu::FrontFace, String> {
    Ok(match v {
        "ccw" => wgpu::FrontFace::Ccw,
        "cw" => wgpu::FrontFace::Cw,
        _ => return Err(err_bad("front face", v)),
    })
}

pub fn cull_mode(v: &str) -> Result<Option<wgpu::Face>, String> {
    Ok(match v {
        "none" => None,
        "front" => Some(wgpu::Face::Front),
        "back" => Some(wgpu::Face::Back),
        _ => return Err(err_bad("cull mode", v)),
    })
}

pub fn index_format(v: &str) -> Result<wgpu::IndexFormat, String> {
    Ok(match v {
        "uint16" => wgpu::IndexFormat::Uint16,
        "uint32" => wgpu::IndexFormat::Uint32,
        _ => return Err(err_bad("index format", v)),
    })
}

pub fn vertex_step_mode(v: &str) -> Result<wgpu::VertexStepMode, String> {
    Ok(match v {
        "vertex" => wgpu::VertexStepMode::Vertex,
        "instance" => wgpu::VertexStepMode::Instance,
        _ => return Err(err_bad("vertex step mode", v)),
    })
}

pub fn blend_factor(v: &str) -> Result<wgpu::BlendFactor, String> {
    Ok(match v {
        "zero" => wgpu::BlendFactor::Zero,
        "one" => wgpu::BlendFactor::One,
        "src" => wgpu::BlendFactor::Src,
        "one-minus-src" => wgpu::BlendFactor::OneMinusSrc,
        "src-alpha" => wgpu::BlendFactor::SrcAlpha,
        "one-minus-src-alpha" => wgpu::BlendFactor::OneMinusSrcAlpha,
        "dst" => wgpu::BlendFactor::Dst,
        "one-minus-dst" => wgpu::BlendFactor::OneMinusDst,
        "dst-alpha" => wgpu::BlendFactor::DstAlpha,
        "one-minus-dst-alpha" => wgpu::BlendFactor::OneMinusDstAlpha,
        "src-alpha-saturated" => wgpu::BlendFactor::SrcAlphaSaturated,
        "constant" => wgpu::BlendFactor::Constant,
        "one-minus-constant" => wgpu::BlendFactor::OneMinusConstant,
        "src1" => wgpu::BlendFactor::Src1,
        "one-minus-src1" => wgpu::BlendFactor::OneMinusSrc1,
        "src1-alpha" => wgpu::BlendFactor::Src1Alpha,
        "one-minus-src1-alpha" => wgpu::BlendFactor::OneMinusSrc1Alpha,
        _ => return Err(err_bad("blend factor", v)),
    })
}

pub fn blend_operation(v: &str) -> Result<wgpu::BlendOperation, String> {
    Ok(match v {
        "add" => wgpu::BlendOperation::Add,
        "subtract" => wgpu::BlendOperation::Subtract,
        "reverse-subtract" => wgpu::BlendOperation::ReverseSubtract,
        "min" => wgpu::BlendOperation::Min,
        "max" => wgpu::BlendOperation::Max,
        _ => return Err(err_bad("blend operation", v)),
    })
}

pub fn stencil_operation(v: &str) -> Result<wgpu::StencilOperation, String> {
    Ok(match v {
        "keep" => wgpu::StencilOperation::Keep,
        "zero" => wgpu::StencilOperation::Zero,
        "replace" => wgpu::StencilOperation::Replace,
        "invert" => wgpu::StencilOperation::Invert,
        "increment-clamp" => wgpu::StencilOperation::IncrementClamp,
        "decrement-clamp" => wgpu::StencilOperation::DecrementClamp,
        "increment-wrap" => wgpu::StencilOperation::IncrementWrap,
        "decrement-wrap" => wgpu::StencilOperation::DecrementWrap,
        _ => return Err(err_bad("stencil operation", v)),
    })
}

pub fn query_type(v: &str) -> Result<wgpu::QueryType, String> {
    Ok(match v {
        "occlusion" => wgpu::QueryType::Occlusion,
        "timestamp" => wgpu::QueryType::Timestamp,
        _ => return Err(err_bad("query type", v)),
    })
}

pub fn texture_dimension(v: &str) -> Result<wgpu::TextureDimension, String> {
    Ok(match v {
        "1d" => wgpu::TextureDimension::D1,
        "2d" => wgpu::TextureDimension::D2,
        "3d" => wgpu::TextureDimension::D3,
        _ => return Err(err_bad("texture dimension", v)),
    })
}

pub fn texture_view_dimension(v: &str) -> Result<wgpu::TextureViewDimension, String> {
    Ok(match v {
        "1d" => wgpu::TextureViewDimension::D1,
        "2d" => wgpu::TextureViewDimension::D2,
        "2d-array" => wgpu::TextureViewDimension::D2Array,
        "cube" => wgpu::TextureViewDimension::Cube,
        "cube-array" => wgpu::TextureViewDimension::CubeArray,
        "3d" => wgpu::TextureViewDimension::D3,
        _ => return Err(err_bad("texture view dimension", v)),
    })
}

pub fn texture_aspect(v: &str) -> Result<wgpu::TextureAspect, String> {
    Ok(match v {
        "all" => wgpu::TextureAspect::All,
        "stencil-only" => wgpu::TextureAspect::StencilOnly,
        "depth-only" => wgpu::TextureAspect::DepthOnly,
        _ => return Err(err_bad("texture aspect", v)),
    })
}

pub fn texture_sample_type(v: &str) -> Result<wgpu::TextureSampleType, String> {
    Ok(match v {
        "float" => wgpu::TextureSampleType::Float { filterable: true },
        "unfilterable-float" => wgpu::TextureSampleType::Float { filterable: false },
        "depth" => wgpu::TextureSampleType::Depth,
        "sint" => wgpu::TextureSampleType::Sint,
        "uint" => wgpu::TextureSampleType::Uint,
        _ => return Err(err_bad("texture sample type", v)),
    })
}

pub fn sampler_binding_type(v: &str) -> Result<wgpu::SamplerBindingType, String> {
    Ok(match v {
        "filtering" => wgpu::SamplerBindingType::Filtering,
        "non-filtering" => wgpu::SamplerBindingType::NonFiltering,
        "comparison" => wgpu::SamplerBindingType::Comparison,
        _ => return Err(err_bad("sampler binding type", v)),
    })
}

pub fn storage_texture_access(v: &str) -> Result<wgpu::StorageTextureAccess, String> {
    Ok(match v {
        "write-only" => wgpu::StorageTextureAccess::WriteOnly,
        "read-only" => wgpu::StorageTextureAccess::ReadOnly,
        "read-write" => wgpu::StorageTextureAccess::ReadWrite,
        _ => return Err(err_bad("storage texture access", v)),
    })
}

pub fn power_preference(v: &str) -> Result<wgpu::PowerPreference, String> {
    Ok(match v {
        "low-power" => wgpu::PowerPreference::LowPower,
        "high-performance" => wgpu::PowerPreference::HighPerformance,
        _ => return Err(err_bad("power preference", v)),
    })
}

pub fn canvas_alpha_mode(v: &str) -> Result<wgpu::CompositeAlphaMode, String> {
    Ok(match v {
        "opaque" => wgpu::CompositeAlphaMode::Opaque,
        "premultiplied" => wgpu::CompositeAlphaMode::PreMultiplied,
        _ => return Err(err_bad("canvas alpha mode", v)),
    })
}

pub fn buffer_usage(bits: u32) -> wgpu::BufferUsages {
    wgpu::BufferUsages::from_bits_truncate(bits)
}

pub fn texture_usage(bits: u32) -> wgpu::TextureUsages {
    wgpu::TextureUsages::from_bits_truncate(bits)
}

pub fn shader_stage(bits: u32) -> wgpu::ShaderStages {
    wgpu::ShaderStages::from_bits_truncate(bits)
}

pub fn map_mode(bits: u32) -> Result<wgpu::MapMode, String> {
    // IDL GPUMapMode.READ=1, WRITE=2.
    match bits {
        1 => Ok(wgpu::MapMode::Read),
        2 => Ok(wgpu::MapMode::Write),
        _ => Err(format!("map mode must be READ(1) or WRITE(2), got {bits}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spot_formats_and_errors() {
        assert_eq!(texture_format("rgba8unorm").unwrap(), wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(texture_format("rgba16float").unwrap(), wgpu::TextureFormat::Rgba16Float);
        assert!(matches!(texture_format("astc-8x8-unorm-srgb").unwrap(), wgpu::TextureFormat::Astc { .. }));
        assert!(texture_format("not-a-format").is_err());
        assert_eq!(vertex_format("float32x3").unwrap(), wgpu::VertexFormat::Float32x3);
        assert!(vertex_format("bogus").is_err());
    }

    #[test]
    fn spot_enums_and_errors() {
        assert_eq!(blend_factor("one-minus-src-alpha").unwrap(), wgpu::BlendFactor::OneMinusSrcAlpha);
        assert_eq!(stencil_operation("decrement-wrap").unwrap(), wgpu::StencilOperation::DecrementWrap);
        assert!(cull_mode("none").unwrap().is_none());
        assert_eq!(cull_mode("back").unwrap(), Some(wgpu::Face::Back));
        assert!(query_type("pipeline-statistics").is_err());
        assert_eq!(map_mode(1).unwrap(), wgpu::MapMode::Read);
        assert!(map_mode(0).is_err());
    }
}
