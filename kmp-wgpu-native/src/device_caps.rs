//! P5 / ADR 0007：精选 features / limits 快照与超限文案。

/// Kotlin `Feature` 枚举序位 → ABI 位旗（须与 `com.jlj.kmp.wgpu.Feature` 对齐）。
pub const FEAT_TEXTURE_COMPRESSION_BC: u32 = 1 << 0;
pub const FEAT_TEXTURE_COMPRESSION_ETC2: u32 = 1 << 1;
pub const FEAT_TEXTURE_COMPRESSION_ASTC: u32 = 1 << 2;
pub const FEAT_FLOAT32_FILTERABLE: u32 = 1 << 3;
pub const FEAT_DEPTH32FLOAT_STENCIL8: u32 = 1 << 4;
pub const FEAT_RG11B10UFLOAT_RENDERABLE: u32 = 1 << 5;

#[derive(Clone, Debug)]
pub struct DeviceCaps {
    /// adapter 快照：机器支持的精选 feature 位集。
    pub available_features: u32,
    /// 已启用（本波恒 0）。
    pub enabled_features: u32,
    pub max_texture_dimension_2d: u32,
    pub max_buffer_size: u64,
    pub max_bind_groups: u32,
    pub max_compute_workgroups_per_dimension: u32,
}

impl DeviceCaps {
    pub fn from_adapter_and_device(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
        let af = adapter.features();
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
        let lim = device.limits();
        Self {
            available_features: available,
            enabled_features: 0,
            max_texture_dimension_2d: lim.max_texture_dimension_2d,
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
