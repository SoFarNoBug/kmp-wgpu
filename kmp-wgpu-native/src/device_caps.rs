//! P5 / ADR 0007–0008：精选 features / limits 快照、mask 映射与超限文案。

/// Kotlin `Feature` 枚举序位 → ABI 位旗（须与 `com.jlj.kmp.wgpu.Feature` 对齐）。
pub const FEAT_TEXTURE_COMPRESSION_BC: u32 = 1 << 0;
pub const FEAT_TEXTURE_COMPRESSION_ETC2: u32 = 1 << 1;
pub const FEAT_TEXTURE_COMPRESSION_ASTC: u32 = 1 << 2;
pub const FEAT_FLOAT32_FILTERABLE: u32 = 1 << 3;
pub const FEAT_DEPTH32FLOAT_STENCIL8: u32 = 1 << 4;
pub const FEAT_RG11B10UFLOAT_RENDERABLE: u32 = 1 << 5;

const KNOWN_FEAT_MASK: u32 = FEAT_TEXTURE_COMPRESSION_BC
    | FEAT_TEXTURE_COMPRESSION_ETC2
    | FEAT_TEXTURE_COMPRESSION_ASTC
    | FEAT_FLOAT32_FILTERABLE
    | FEAT_DEPTH32FLOAT_STENCIL8
    | FEAT_RG11B10UFLOAT_RENDERABLE;

fn feat_name(bit: u32) -> &'static str {
    match bit {
        FEAT_TEXTURE_COMPRESSION_BC => "TextureCompressionBc",
        FEAT_TEXTURE_COMPRESSION_ETC2 => "TextureCompressionEtc2",
        FEAT_TEXTURE_COMPRESSION_ASTC => "TextureCompressionAstc",
        FEAT_FLOAT32_FILTERABLE => "Float32Filterable",
        FEAT_DEPTH32FLOAT_STENCIL8 => "Depth32FloatStencil8",
        FEAT_RG11B10UFLOAT_RENDERABLE => "Rg11B10UfloatRenderable",
        _ => "Unknown",
    }
}

/// ABI 短表位旗 → wgpu Features；未知 bit 拒绝。
pub fn mask_to_wgpu_features(mask: u32) -> Result<wgpu::Features, String> {
    let unknown = mask & !KNOWN_FEAT_MASK;
    if unknown != 0 {
        return Err(format!(
            "required feature not supported: unknown mask bits=0x{unknown:x}"
        ));
    }
    let mut f = wgpu::Features::empty();
    if mask & FEAT_TEXTURE_COMPRESSION_BC != 0 {
        f |= wgpu::Features::TEXTURE_COMPRESSION_BC;
    }
    if mask & FEAT_TEXTURE_COMPRESSION_ETC2 != 0 {
        f |= wgpu::Features::TEXTURE_COMPRESSION_ETC2;
    }
    if mask & FEAT_TEXTURE_COMPRESSION_ASTC != 0 {
        f |= wgpu::Features::TEXTURE_COMPRESSION_ASTC;
    }
    if mask & FEAT_FLOAT32_FILTERABLE != 0 {
        f |= wgpu::Features::FLOAT32_FILTERABLE;
    }
    if mask & FEAT_DEPTH32FLOAT_STENCIL8 != 0 {
        f |= wgpu::Features::DEPTH32FLOAT_STENCIL8;
    }
    if mask & FEAT_RG11B10UFLOAT_RENDERABLE != 0 {
        f |= wgpu::Features::RG11B10UFLOAT_RENDERABLE;
    }
    Ok(f)
}

/// 校验 required mask 均在 adapter 支持集内；缺则文案含 `required feature not supported` + 名。
pub fn validate_required_against_adapter(
    adapter: &wgpu::Adapter,
    required_mask: u32,
) -> Result<wgpu::Features, String> {
        let required = mask_to_wgpu_features(required_mask)?;
    let af = adapter.features();
    for bit in [
        FEAT_TEXTURE_COMPRESSION_BC,
        FEAT_TEXTURE_COMPRESSION_ETC2,
        FEAT_TEXTURE_COMPRESSION_ASTC,
        FEAT_FLOAT32_FILTERABLE,
        FEAT_DEPTH32FLOAT_STENCIL8,
        FEAT_RG11B10UFLOAT_RENDERABLE,
    ] {
        if required_mask & bit == 0 {
            continue;
        }
        let wf = mask_to_wgpu_features(bit).expect("single known bit");
        if !af.contains(wf) {
            return Err(format!(
                "required feature not supported: {}",
                feat_name(bit)
            ));
        }
    }
    Ok(required)
}

/// 若 adapter 支持则并入 `TIMESTAMP_QUERY`（不进短表；供 createQuerySet 开箱可用）。
pub fn with_optional_timestamp_query(
    adapter: &wgpu::Adapter,
    required: wgpu::Features,
) -> wgpu::Features {
    let mut f = required;
    if adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
        f |= wgpu::Features::TIMESTAMP_QUERY;
    }
    f
}

fn short_table_mask_from_wgpu(af: wgpu::Features) -> u32 {
    let mut available = 0u32;
    if af.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) {
        available |= FEAT_TEXTURE_COMPRESSION_BC;
    }
    if af.contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2) {
        available |= FEAT_TEXTURE_COMPRESSION_ETC2;
    }
    if af.contains(wgpu::Features::TEXTURE_COMPRESSION_ASTC) {
        available |= FEAT_TEXTURE_COMPRESSION_ASTC;
    }
    if af.contains(wgpu::Features::FLOAT32_FILTERABLE) {
        available |= FEAT_FLOAT32_FILTERABLE;
    }
    if af.contains(wgpu::Features::DEPTH32FLOAT_STENCIL8) {
        available |= FEAT_DEPTH32FLOAT_STENCIL8;
    }
    if af.contains(wgpu::Features::RG11B10UFLOAT_RENDERABLE) {
        available |= FEAT_RG11B10UFLOAT_RENDERABLE;
    }
    available
}

#[derive(Clone, Debug)]
pub struct DeviceCaps {
    /// adapter 快照：机器支持的精选 feature 位集。
    pub available_features: u32,
    /// 已启用（短表 ∩ device.features）。
    pub enabled_features: u32,
    pub max_texture_dimension_2d: u32,
    pub max_buffer_size: u64,
    pub max_bind_groups: u32,
    pub max_compute_workgroups_per_dimension: u32,
}

impl DeviceCaps {
    pub fn from_adapter_and_device(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
        let available = short_table_mask_from_wgpu(adapter.features());
        let enabled = short_table_mask_from_wgpu(device.features());
        let lim = device.limits();
        // Ohos 部分 HAL 回报 tex2d=0；对外快照抬到 downlevel 默认，避免上层误判全拒。
        let tex2d = if lim.max_texture_dimension_2d == 0 {
            wgpu::Limits::downlevel_webgl2_defaults().max_texture_dimension_2d
        } else {
            lim.max_texture_dimension_2d
        };
        Self {
            available_features: available,
            enabled_features: enabled,
            max_texture_dimension_2d: tex2d,
            max_buffer_size: lim.max_buffer_size,
            max_bind_groups: lim.max_bind_groups,
            max_compute_workgroups_per_dimension: lim.max_compute_workgroups_per_dimension,
        }
    }

    /// 扁平 long[4]：tex2d, bufferSize, bindGroups, computeWorkgroupsPerDim
    pub fn limits_flat(&self) -> [u64; 4] {
        [
            self.max_texture_dimension_2d as u64,
            self.max_buffer_size,
            self.max_bind_groups as u64,
            self.max_compute_workgroups_per_dimension as u64,
        ]
    }

    pub fn check_buffer_size(&self, size_bytes: u64) -> Result<(), String> {
        if size_bytes > self.max_buffer_size {
            return Err(format!(
                "limits exceeded: maxBufferSize requested={size_bytes} limit={}",
                self.max_buffer_size
            ));
        }
        Ok(())
    }

    pub fn check_texture_2d(&self, width: u32, height: u32) -> Result<(), String> {
        let lim = self.max_texture_dimension_2d;
        // Ohos GLES/部分 HAL 偶发回报 max_texture_dimension_2d=0；0 视为未上报，交给 wgpu 本机校验。
        if lim == 0 {
            return Ok(());
        }
        if width > lim {
            return Err(format!(
                "limits exceeded: maxTextureDimension2D requested={width} limit={lim}"
            ));
        }
        if height > lim {
            return Err(format!(
                "limits exceeded: maxTextureDimension2D requested={height} limit={lim}"
            ));
        }
        Ok(())
    }
}
