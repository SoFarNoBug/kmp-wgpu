//! H5 wasm 泵帧 Session：包装 [`crate::fullscreen_pass`]；HtmlCanvas / OffscreenCanvas。
//! 另：无窗口 Device [`OffscreenDeviceSession`]（wasm）；ModelPass [`KmpWgpuModelSession`]。

use crate::compute_readback::{HeadlessCompute, SAMPLE_DOUBLE_WGSL};
use crate::fullscreen_pass::FullscreenSessionCore;
use crate::model_pass::ModelSessionCore;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, OffscreenCanvas};

#[wasm_bindgen]
pub struct KmpWgpuSession {
    inner: FullscreenSessionCore,
}

#[wasm_bindgen]
impl KmpWgpuSession {
    /// 异步创建 Session；`target` 为 `HtmlCanvasElement` 或 `OffscreenCanvas`。
    /// `required_features`：ADR 0008 精选 Feature 位旗（可 0）。
    pub async fn create(
        target: JsValue,
        required_features: u32,
    ) -> Result<KmpWgpuSession, JsValue> {
        console_error_panic_hook::set_once();
        if let Ok(canvas) = target.clone().dyn_into::<HtmlCanvasElement>() {
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            return Self::create_with_surface(
                wgpu::SurfaceTarget::Canvas(canvas),
                width,
                height,
                required_features,
            )
            .await;
        }
        if let Ok(canvas) = target.dyn_into::<OffscreenCanvas>() {
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            return Self::create_with_surface(
                wgpu::SurfaceTarget::OffscreenCanvas(canvas),
                width,
                height,
                required_features,
            )
            .await;
        }
        Err(JsValue::from_str(
            "create: target must be HtmlCanvasElement or OffscreenCanvas",
        ))
    }

    async fn create_with_surface(
        target: wgpu::SurfaceTarget<'static>,
        width: u32,
        height: u32,
        required_features: u32,
    ) -> Result<KmpWgpuSession, JsValue> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL;
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(target)
            .map_err(|e| JsValue::from_str(&format!("create_surface: {e}")))?;
        let inner = FullscreenSessionCore::create_with_surface(
            instance,
            surface,
            width,
            height,
            true,
            required_features,
        )
        .await
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(Self { inner })
    }

    #[wasm_bindgen(js_name = backendId)]
    pub fn backend_id(&self) -> String {
        self.inner.backend_id.to_string()
    }

    /// 业务 WGSL 片元正文（须含 `@fragment fn fs_main`）；空串清除后 tick 只清屏。
    #[wasm_bindgen(js_name = setFragmentShader)]
    pub fn set_fragment_shader(&mut self, fs: &str) -> Result<(), JsValue> {
        self.inner
            .set_fragment_shader(fs)
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = setPlaying)]
    pub fn set_playing(&mut self, playing: bool) {
        self.inner.set_playing(playing);
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.inner.resize(width, height);
    }

    /// 推进一帧；`dt_secs` 为秒。未 playing 时跳过 GPU（保留上一帧）。
    pub fn tick(&mut self, dt_secs: f32) -> Result<(), JsValue> {
        self.inner
            .tick(dt_secs)
            .map_err(|e| JsValue::from_str(&e))
    }

    /// P4 细 Present：acquire swap（与 tick 互斥）。
    #[wasm_bindgen(js_name = getCurrentTexture)]
    pub fn get_current_texture(&mut self) -> Result<(), JsValue> {
        self.inner
            .get_current_texture_fine()
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = createCurrentView)]
    pub fn create_current_view(&mut self) -> Result<f64, JsValue> {
        self.inner
            .create_current_view()
            .map(|p| p as u64 as f64)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn present(&mut self) -> Result<(), JsValue> {
        self.inner
            .present_frame()
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = preferredFormat)]
    pub fn preferred_format(&self) -> u32 {
        self.inner.preferred_format_code()
    }

    #[wasm_bindgen(js_name = submitOps)]
    pub fn submit_ops(&mut self, ops: js_sys::Uint8Array) -> Result<(), JsValue> {
        let mut bytes = vec![0u8; ops.length() as usize];
        ops.copy_to(&mut bytes);
        unsafe { self.inner.submit_ops_fine(&bytes) }.map_err(|e| JsValue::from_str(&e))
    }

    /// 停旧泵：drive_mode → Idle（Fine ↔ Fullscreen 切换）。
    #[wasm_bindgen(js_name = resetDriveMode)]
    pub fn reset_drive_mode(&mut self) -> Result<(), JsValue> {
        self.inner
            .reset_drive_mode()
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = availableFeatures)]
    pub fn available_features(&self) -> u32 {
        self.inner.caps.available_features
    }

    #[wasm_bindgen(js_name = enabledFeatures)]
    pub fn enabled_features(&self) -> u32 {
        self.inner.caps.enabled_features
    }

    /// `[maxTextureDimension2D, maxBufferSize, maxBindGroups, maxComputeWorkgroupsPerDimension]`
    #[wasm_bindgen(js_name = limitsFlat)]
    pub fn limits_flat(&self) -> js_sys::Array {
        let flat = self.inner.caps.limits_flat();
        let arr = js_sys::Array::new_with_length(4);
        arr.set(0, JsValue::from_f64(flat[0] as f64));
        arr.set(1, JsValue::from_f64(flat[1] as f64));
        arr.set(2, JsValue::from_f64(flat[2] as f64));
        arr.set(3, JsValue::from_f64(flat[3] as f64));
        arr
    }

    /// 最近一次错误码（setFragmentShader / tick / uncaptured）。
    #[wasm_bindgen(js_name = lastErrorCode)]
    pub fn last_error_code(&self) -> String {
        self.inner.last_error().0
    }

    /// 最近一次错误文案。
    #[wasm_bindgen(js_name = lastErrorMessage)]
    pub fn last_error_message(&self) -> String {
        self.inner.last_error().1
    }

    /// 取出 pending 错误队列（含 uncaptured）；元素为 `{code, message}`。
    #[wasm_bindgen(js_name = drainErrors)]
    pub fn drain_errors(&self) -> js_sys::Array {
        let out = js_sys::Array::new();
        for (code, message) in self.inner.drain_errors() {
            let obj = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("code"), &JsValue::from_str(&code));
            let _ = js_sys::Reflect::set(
                &obj,
                &JsValue::from_str("message"),
                &JsValue::from_str(&message),
            );
            out.push(&obj);
        }
        out
    }

    // --- Fine Present 资源（与 OffscreenDeviceSession 同形；经 FullscreenSessionCore::fine）---

    #[wasm_bindgen(js_name = createBuffer)]
    pub fn create_buffer(&self, size_bytes: f64, usage: u32) -> Result<f64, JsValue> {
        let ptr = self
            .inner
            .fine()
            .create_buffer(size_bytes as u64, usage)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(ptr as u64 as f64)
    }

    #[wasm_bindgen(js_name = writeBuffer)]
    pub fn write_buffer(
        &self,
        buffer: f64,
        offset: f64,
        data: js_sys::Uint8Array,
    ) -> Result<(), JsValue> {
        let mut bytes = vec![0u8; data.length() as usize];
        data.copy_to(&mut bytes);
        unsafe {
            self.inner.fine().write_buffer(
                buffer as u64 as *mut wgpu::Buffer,
                offset as u64,
                &bytes,
            )
        }
        .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = destroyBuffer)]
    pub fn destroy_buffer(&self, buffer: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_buffer(buffer as u64 as *mut wgpu::Buffer);
        }
    }

    #[wasm_bindgen(js_name = createShaderModule)]
    pub fn create_shader_module(&self, wgsl: &str) -> Result<f64, JsValue> {
        let p = self
            .inner
            .fine()
            .create_shader_module(wgsl)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyShaderModule)]
    pub fn destroy_shader_module(&self, module: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_shader_module(module as u64 as *mut wgpu::ShaderModule);
        }
    }

    #[wasm_bindgen(js_name = createBindGroupLayout)]
    pub fn create_bind_group_layout(&self, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = self
            .inner
            .fine()
            .create_bind_group_layout(&bytes)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyBindGroupLayout)]
    pub fn destroy_bind_group_layout(&self, layout: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_bind_group_layout(layout as u64 as *mut wgpu::BindGroupLayout);
        }
    }

    #[wasm_bindgen(js_name = createPipelineLayout)]
    pub fn create_pipeline_layout(&self, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = unsafe { self.inner.fine().create_pipeline_layout(&bytes) }
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyPipelineLayout)]
    pub fn destroy_pipeline_layout(&self, layout: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_pipeline_layout(layout as u64 as *mut wgpu::PipelineLayout);
        }
    }

    #[wasm_bindgen(js_name = createBindGroup)]
    pub fn create_bind_group(&self, layout: f64, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = unsafe {
            self.inner
                .fine()
                .create_bind_group(layout as u64 as *mut wgpu::BindGroupLayout, &bytes)
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyBindGroup)]
    pub fn destroy_bind_group(&self, group: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_bind_group(group as u64 as *mut wgpu::BindGroup);
        }
    }

    #[wasm_bindgen(js_name = createTexture)]
    pub fn create_texture(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage: u32,
        mip_level_count: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.fine().create_texture(
                width,
                height,
                format,
                usage,
                mip_level_count.max(1),
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    /// ADR 0010：带 depthOrArrayLayers + viewDimension（cube / 2d-array）。
    #[wasm_bindgen(js_name = createTextureEx)]
    pub fn create_texture_ex(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage: u32,
        mip_level_count: u32,
        depth_or_array_layers: u32,
        view_dimension: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.fine().create_texture_ex(
                width,
                height,
                format,
                usage,
                mip_level_count.max(1),
                depth_or_array_layers.max(1),
                view_dimension,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyTexture)]
    pub fn destroy_texture(&self, texture: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_texture(texture as u64 as *mut wgpu::Texture);
        }
    }

    #[wasm_bindgen(js_name = createTextureView)]
    pub fn create_texture_view(
        &self,
        texture: f64,
        base_mip_level: u32,
        mip_level_count: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.fine().create_texture_view(
                texture as u64 as *mut wgpu::Texture,
                base_mip_level,
                mip_level_count,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    /// ADR 0010：mip + array layer + view dimension。
    #[wasm_bindgen(js_name = createTextureViewEx)]
    pub fn create_texture_view_ex(
        &self,
        texture: f64,
        base_mip_level: u32,
        mip_level_count: u32,
        base_array_layer: u32,
        array_layer_count: u32,
        dimension: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.fine().create_texture_view_ex(
                texture as u64 as *mut wgpu::Texture,
                base_mip_level,
                mip_level_count,
                base_array_layer,
                array_layer_count,
                dimension,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyTextureView)]
    pub fn destroy_texture_view(&self, view: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_texture_view(view as u64 as *mut wgpu::TextureView);
        }
    }

    #[wasm_bindgen(js_name = writeTexture)]
    pub fn write_texture(
        &self,
        texture: f64,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: &[u8],
        data_offset: u32,
        bytes_per_row: u32,
        rows_per_image: u32,
    ) -> Result<(), JsValue> {
        let off = data_offset as usize;
        if off > data.len() {
            return Err(JsValue::from_str("writeTexture: data_offset out of range"));
        }
        unsafe {
            self.inner.fine().write_texture(
                texture as u64 as *mut wgpu::Texture,
                mip_level,
                origin_x,
                origin_y,
                width,
                height,
                depth.max(1),
                &data[off..],
                bytes_per_row,
                rows_per_image,
            )
        }
        .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = createSampler)]
    pub fn create_sampler(&self, desc: &[u8]) -> Result<f64, JsValue> {
        let p = self
            .inner
            .fine()
            .create_sampler(desc)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroySampler)]
    pub fn destroy_sampler(&self, sampler: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_sampler(sampler as u64 as *mut wgpu::Sampler);
        }
    }

    #[wasm_bindgen(js_name = createRenderPipeline)]
    pub fn create_render_pipeline(
        &self,
        layout: f64,
        vs: f64,
        vs_entry: &str,
        fs: f64,
        fs_entry: &str,
        color_format: u32,
        vertex_blob: js_sys::Uint8Array,
    ) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; vertex_blob.length() as usize];
        vertex_blob.copy_to(&mut bytes);
        let layout_ptr = if layout == 0.0 {
            std::ptr::null_mut()
        } else {
            layout as u64 as *mut wgpu::PipelineLayout
        };
        let p = unsafe {
            self.inner.fine().create_render_pipeline(
                layout_ptr,
                vs as u64 as *mut wgpu::ShaderModule,
                vs_entry,
                fs as u64 as *mut wgpu::ShaderModule,
                fs_entry,
                color_format,
                &bytes,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyRenderPipeline)]
    pub fn destroy_render_pipeline(&self, pipeline: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_render_pipeline(pipeline as u64 as *mut wgpu::RenderPipeline);
        }
    }

    /// 释放 Session（宿主卸岛时调用）。
    pub fn destroy(self) {
        // drop inner
    }
}

/// 无窗口 Device（细 API + ComputeReadback 糖）；与 [`KmpWgpuSession`] 分型，勿混用。
#[wasm_bindgen(js_name = OffscreenDeviceSession)]
pub struct OffscreenDeviceSession {
    inner: HeadlessCompute,
}

#[wasm_bindgen(js_class = OffscreenDeviceSession)]
impl OffscreenDeviceSession {
    /// 无 canvas 建 Device/Queue（WebGPU / WebGL 回退由实例 backends 决定）。
    /// `required_features`：ADR 0008 精选 Feature 位旗（可 0）。
    pub async fn create(required_features: u32) -> Result<OffscreenDeviceSession, JsValue> {
        console_error_panic_hook::set_once();
        let inner = HeadlessCompute::create(true, required_features)
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(Self { inner })
    }

    #[wasm_bindgen(js_name = backendId)]
    pub fn backend_id(&self) -> String {
        self.inner.backend_id.to_string()
    }

    #[wasm_bindgen(js_name = availableFeatures)]
    pub fn available_features(&self) -> u32 {
        self.inner.caps.available_features
    }

    #[wasm_bindgen(js_name = enabledFeatures)]
    pub fn enabled_features(&self) -> u32 {
        self.inner.caps.enabled_features
    }

    /// `[maxTextureDimension2D, maxBufferSize, maxBindGroups, maxComputeWorkgroupsPerDimension]`
    #[wasm_bindgen(js_name = limitsFlat)]
    pub fn limits_flat(&self) -> js_sys::Array {
        let flat = self.inner.caps.limits_flat();
        let arr = js_sys::Array::new_with_length(4);
        arr.set(0, JsValue::from_f64(flat[0] as f64));
        arr.set(1, JsValue::from_f64(flat[1] as f64));
        arr.set(2, JsValue::from_f64(flat[2] as f64));
        arr.set(3, JsValue::from_f64(flat[3] as f64));
        arr
    }

    /// 默认示例 WGSL：`out[i] = in[i] * 2`。
    #[wasm_bindgen(js_name = sampleDoubleWgsl)]
    pub fn sample_double_wgsl() -> String {
        SAMPLE_DOUBLE_WGSL.to_string()
    }

    /// P0：创建 Buffer；返回不透明数值句柄。
    #[wasm_bindgen(js_name = createBuffer)]
    pub fn create_buffer(&self, size_bytes: f64, usage: u32) -> Result<f64, JsValue> {
        let ptr = self
            .inner
            .create_buffer(size_bytes as u64, usage)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(ptr as u64 as f64)
    }

    #[wasm_bindgen(js_name = writeBuffer)]
    pub fn write_buffer(
        &self,
        buffer: f64,
        offset: f64,
        data: js_sys::Uint8Array,
    ) -> Result<(), JsValue> {
        let mut bytes = vec![0u8; data.length() as usize];
        data.copy_to(&mut bytes);
        unsafe {
            self.inner
                .write_buffer(buffer as u64 as *mut wgpu::Buffer, offset as u64, &bytes)
        }
        .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = destroyBuffer)]
    pub fn destroy_buffer(&self, buffer: f64) {
        let _ = self;
        unsafe {
            HeadlessCompute::destroy_buffer(buffer as u64 as *mut wgpu::Buffer);
        }
    }

    #[wasm_bindgen(js_name = createShaderModule)]
    pub fn create_shader_module(&self, wgsl: &str) -> Result<f64, JsValue> {
        let p = self
            .inner
            .create_shader_module(wgsl)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyShaderModule)]
    pub fn destroy_shader_module(&self, module: f64) {
        unsafe {
            HeadlessCompute::destroy_shader_module(module as u64 as *mut wgpu::ShaderModule);
        }
    }

    #[wasm_bindgen(js_name = createBindGroupLayout)]
    pub fn create_bind_group_layout(&self, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = self
            .inner
            .create_bind_group_layout(&bytes)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyBindGroupLayout)]
    pub fn destroy_bind_group_layout(&self, layout: f64) {
        unsafe {
            HeadlessCompute::destroy_bind_group_layout(layout as u64 as *mut wgpu::BindGroupLayout);
        }
    }

    #[wasm_bindgen(js_name = createPipelineLayout)]
    pub fn create_pipeline_layout(&self, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = unsafe { self.inner.create_pipeline_layout(&bytes) }
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyPipelineLayout)]
    pub fn destroy_pipeline_layout(&self, layout: f64) {
        unsafe {
            HeadlessCompute::destroy_pipeline_layout(layout as u64 as *mut wgpu::PipelineLayout);
        }
    }

    #[wasm_bindgen(js_name = createComputePipeline)]
    pub fn create_compute_pipeline(
        &self,
        layout: f64,
        module: f64,
        entry_point: &str,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.create_compute_pipeline(
                layout as u64 as *mut wgpu::PipelineLayout,
                module as u64 as *mut wgpu::ShaderModule,
                entry_point,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyComputePipeline)]
    pub fn destroy_compute_pipeline(&self, pipeline: f64) {
        unsafe {
            HeadlessCompute::destroy_compute_pipeline(
                pipeline as u64 as *mut wgpu::ComputePipeline,
            );
        }
    }

    #[wasm_bindgen(js_name = createBindGroup)]
    pub fn create_bind_group(&self, layout: f64, blob: js_sys::Uint8Array) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; blob.length() as usize];
        blob.copy_to(&mut bytes);
        let p = unsafe {
            self.inner
                .create_bind_group(layout as u64 as *mut wgpu::BindGroupLayout, &bytes)
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyBindGroup)]
    pub fn destroy_bind_group(&self, group: f64) {
        unsafe {
            HeadlessCompute::destroy_bind_group(group as u64 as *mut wgpu::BindGroup);
        }
    }

    #[wasm_bindgen(js_name = createTexture)]
    pub fn create_texture(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage: u32,
        mip_level_count: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner
                .create_texture(width, height, format, usage, mip_level_count.max(1))
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    /// ADR 0010：带 depthOrArrayLayers + viewDimension（cube / 2d-array）。
    #[wasm_bindgen(js_name = createTextureEx)]
    pub fn create_texture_ex(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage: u32,
        mip_level_count: u32,
        depth_or_array_layers: u32,
        view_dimension: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.create_texture_ex(
                width,
                height,
                format,
                usage,
                mip_level_count.max(1),
                depth_or_array_layers.max(1),
                view_dimension,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyTexture)]
    pub fn destroy_texture(&self, texture: f64) {
        unsafe {
            HeadlessCompute::destroy_texture(texture as u64 as *mut wgpu::Texture);
        }
    }

    #[wasm_bindgen(js_name = createTextureView)]
    pub fn create_texture_view(
        &self,
        texture: f64,
        base_mip_level: u32,
        mip_level_count: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.create_texture_view(
                texture as u64 as *mut wgpu::Texture,
                base_mip_level,
                mip_level_count,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    /// ADR 0010：mip + array layer + view dimension。
    #[wasm_bindgen(js_name = createTextureViewEx)]
    pub fn create_texture_view_ex(
        &self,
        texture: f64,
        base_mip_level: u32,
        mip_level_count: u32,
        base_array_layer: u32,
        array_layer_count: u32,
        dimension: u32,
    ) -> Result<f64, JsValue> {
        let p = unsafe {
            self.inner.create_texture_view_ex(
                texture as u64 as *mut wgpu::Texture,
                base_mip_level,
                mip_level_count,
                base_array_layer,
                array_layer_count,
                dimension,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyTextureView)]
    pub fn destroy_texture_view(&self, view: f64) {
        unsafe {
            HeadlessCompute::destroy_texture_view(view as u64 as *mut wgpu::TextureView);
        }
    }

    #[wasm_bindgen(js_name = writeTexture)]
    pub fn write_texture(
        &self,
        texture: f64,
        mip_level: u32,
        origin_x: u32,
        origin_y: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: &[u8],
        data_offset: u32,
        bytes_per_row: u32,
        rows_per_image: u32,
    ) -> Result<(), JsValue> {
        let off = data_offset as usize;
        if off > data.len() {
            return Err(JsValue::from_str("writeTexture: data_offset out of range"));
        }
        unsafe {
            self.inner.write_texture(
                texture as u64 as *mut wgpu::Texture,
                mip_level,
                origin_x,
                origin_y,
                width,
                height,
                depth.max(1),
                &data[off..],
                bytes_per_row,
                rows_per_image,
            )
        }
        .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = createSampler)]
    pub fn create_sampler(&self, desc: &[u8]) -> Result<f64, JsValue> {
        let p = self
            .inner
            .create_sampler(desc)
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroySampler)]
    pub fn destroy_sampler(&self, sampler: f64) {
        unsafe {
            HeadlessCompute::destroy_sampler(sampler as u64 as *mut wgpu::Sampler);
        }
    }

    #[wasm_bindgen(js_name = createRenderPipeline)]
    pub fn create_render_pipeline(
        &self,
        layout: f64,
        vs: f64,
        vs_entry: &str,
        fs: f64,
        fs_entry: &str,
        color_format: u32,
        vertex_blob: js_sys::Uint8Array,
    ) -> Result<f64, JsValue> {
        let mut bytes = vec![0u8; vertex_blob.length() as usize];
        vertex_blob.copy_to(&mut bytes);
        let layout_ptr = if layout == 0.0 {
            std::ptr::null_mut()
        } else {
            layout as u64 as *mut wgpu::PipelineLayout
        };
        let p = unsafe {
            self.inner.create_render_pipeline(
                layout_ptr,
                vs as u64 as *mut wgpu::ShaderModule,
                vs_entry,
                fs as u64 as *mut wgpu::ShaderModule,
                fs_entry,
                color_format,
                &bytes,
            )
        }
        .map_err(|e| JsValue::from_str(&e))?;
        Ok(p as u64 as f64)
    }

    #[wasm_bindgen(js_name = destroyRenderPipeline)]
    pub fn destroy_render_pipeline(&self, pipeline: f64) {
        unsafe {
            HeadlessCompute::destroy_render_pipeline(pipeline as u64 as *mut wgpu::RenderPipeline);
        }
    }

    #[wasm_bindgen(js_name = submitOps)]
    pub fn submit_ops(&self, ops: js_sys::Uint8Array) -> Result<(), JsValue> {
        let mut bytes = vec![0u8; ops.length() as usize];
        ops.copy_to(&mut bytes);
        unsafe { self.inner.submit_ops(&bytes) }.map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = mapRead)]
    pub async fn map_read(&self, buffer: f64) -> Result<js_sys::Uint8Array, JsValue> {
        let buf_ptr = buffer as u64 as *mut wgpu::Buffer;
        if buf_ptr.is_null() {
            return Err(JsValue::from_str("mapRead: null buffer"));
        }
        let size = unsafe { (*buf_ptr).size() } as usize;
        let mut out = vec![0u8; size];
        unsafe { self.inner.map_read(buf_ptr, &mut out) }
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        Ok(js_sys::Uint8Array::from(out.as_slice()))
    }

    /// 粗块：WGSL compute + Float32Array 回读。
    #[wasm_bindgen(js_name = runF32)]
    pub async fn run_f32(
        &self,
        wgsl: &str,
        input: js_sys::Float32Array,
        workgroup_count_x: u32,
    ) -> Result<js_sys::Float32Array, JsValue> {
        let mut buf = vec![0f32; input.length() as usize];
        input.copy_to(&mut buf);
        let out = self
            .inner
            .run_f32(wgsl, &buf, workgroup_count_x.max(1))
            .await
            .map_err(|e| JsValue::from_str(&e))?;
        let arr = js_sys::Float32Array::new_with_length(out.len() as u32);
        arr.copy_from(&out);
        Ok(arr)
    }

    pub fn destroy(self) {
        // drop
    }
}

/// ModelPass · 独立网格 Present（ADR 0020）；与 [`KmpWgpuSession`] 分型，勿混用。
#[wasm_bindgen]
pub struct KmpWgpuModelSession {
    inner: ModelSessionCore,
}

#[wasm_bindgen]
impl KmpWgpuModelSession {
    /// 异步创建；仅 **BROWSER_WEBGPU**（无 WebGPU → 失败，禁止 WebGL 冒充）。
    pub async fn create(target: JsValue) -> Result<KmpWgpuModelSession, JsValue> {
        console_error_panic_hook::set_once();
        if let Ok(canvas) = target.clone().dyn_into::<HtmlCanvasElement>() {
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            return Self::create_with_surface(
                wgpu::SurfaceTarget::Canvas(canvas),
                width,
                height,
            )
            .await;
        }
        if let Ok(canvas) = target.dyn_into::<OffscreenCanvas>() {
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            return Self::create_with_surface(
                wgpu::SurfaceTarget::OffscreenCanvas(canvas),
                width,
                height,
            )
            .await;
        }
        Err(JsValue::from_str(
            "model create: target must be HtmlCanvasElement or OffscreenCanvas",
        ))
    }

    async fn create_with_surface(
        target: wgpu::SurfaceTarget<'static>,
        width: u32,
        height: u32,
    ) -> Result<KmpWgpuModelSession, JsValue> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        // Honest: WebGPU only — no GL stand-in for ModelPass (ADR 0020).
        desc.backends = wgpu::Backends::BROWSER_WEBGPU;
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(target)
            .map_err(|e| JsValue::from_str(&format!("model create_surface: {e}")))?;
        let inner =
            ModelSessionCore::create_with_surface(instance, surface, width, height, true)
                .await
                .map_err(|e| JsValue::from_str(&e))?;
        Ok(Self { inner })
    }

    #[wasm_bindgen(js_name = backendId)]
    pub fn backend_id(&self) -> String {
        self.inner.backend_id.to_string()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.inner.resize(width, height);
    }

    /// interleaved pos3+nrm3+uv2；indices 为三角索引（u32）。
    #[wasm_bindgen(js_name = setMeshes)]
    pub fn set_meshes(
        &mut self,
        verts: js_sys::Float32Array,
        indices: js_sys::Uint32Array,
    ) -> Result<(), JsValue> {
        let mut v = vec![0f32; verts.length() as usize];
        verts.copy_to(&mut v);
        let mut i = vec![0u32; indices.length() as usize];
        indices.copy_to(&mut i);
        self.inner
            .set_meshes(&v, &i)
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = setFrame)]
    pub fn set_frame(
        &mut self,
        mvp: js_sys::Float32Array,
        color: js_sys::Float32Array,
        lit: bool,
        light_dir: js_sys::Float32Array,
    ) -> Result<(), JsValue> {
        if mvp.length() < 16 || color.length() < 4 || light_dir.length() < 3 {
            return Err(JsValue::from_str(
                "setFrame: need mvp[16], color[4], lightDir[3]",
            ));
        }
        let mut mvp_arr = [0f32; 16];
        for i in 0..16 {
            mvp_arr[i] = mvp.get_index(i as u32);
        }
        let mut color_arr = [0f32; 4];
        for i in 0..4 {
            color_arr[i] = color.get_index(i as u32);
        }
        let ld = [
            light_dir.get_index(0),
            light_dir.get_index(1),
            light_dir.get_index(2),
        ];
        self.inner.set_frame(&mvp_arr, &color_arr, lit, &ld);
        Ok(())
    }

    #[wasm_bindgen(js_name = setMaterial)]
    pub fn set_material(&mut self, metallic: f32, roughness: f32) {
        self.inner.set_material(metallic, roughness);
    }

    #[wasm_bindgen(js_name = setEye)]
    pub fn set_eye(&mut self, eye: js_sys::Float32Array) -> Result<(), JsValue> {
        if eye.length() < 3 {
            return Err(JsValue::from_str("setEye: need xyz[3]"));
        }
        self.inner
            .set_eye(&[eye.get_index(0), eye.get_index(1), eye.get_index(2)]);
        Ok(())
    }

    #[wasm_bindgen(js_name = setLights)]
    pub fn set_lights(
        &mut self,
        dirs: js_sys::Float32Array,
        colors: js_sys::Float32Array,
        intensities: js_sys::Float32Array,
    ) {
        let n = (dirs.length() as usize / 3)
            .min(colors.length() as usize / 3)
            .min(intensities.length() as usize)
            .min(8);
        let mut ds = Vec::with_capacity(n);
        let mut cs = Vec::with_capacity(n);
        let mut is = Vec::with_capacity(n);
        for i in 0..n {
            let di = (i * 3) as u32;
            ds.push([
                dirs.get_index(di),
                dirs.get_index(di + 1),
                dirs.get_index(di + 2),
            ]);
            cs.push([
                colors.get_index(di),
                colors.get_index(di + 1),
                colors.get_index(di + 2),
            ]);
            is.push(intensities.get_index(i as u32));
        }
        self.inner.set_lights(&ds, &cs, &is);
    }

    #[wasm_bindgen(js_name = setBaseColorRgba)]
    pub fn set_base_color_rgba(
        &mut self,
        rgba: js_sys::Uint8Array,
        width: u32,
        height: u32,
    ) -> Result<(), JsValue> {
        let mut bytes = vec![0u8; rgba.length() as usize];
        rgba.copy_to(&mut bytes);
        self.inner
            .set_base_color_rgba(&bytes, width, height)
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = clearBaseColor)]
    pub fn clear_base_color(&mut self) {
        self.inner.clear_base_color_texture();
    }

    #[wasm_bindgen(js_name = setPlaying)]
    pub fn set_playing(&mut self, playing: bool) {
        self.inner.set_playing(playing);
    }

    pub fn tick(&mut self, dt_secs: f32) -> Result<(), JsValue> {
        self.inner
            .tick(dt_secs)
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(js_name = lastErrorCode)]
    pub fn last_error_code(&self) -> String {
        self.inner.last_error().0
    }

    #[wasm_bindgen(js_name = lastErrorMessage)]
    pub fn last_error_message(&self) -> String {
        self.inner.last_error().1
    }

    #[wasm_bindgen(js_name = drainErrors)]
    pub fn drain_errors(&self) -> js_sys::Array {
        let out = js_sys::Array::new();
        for (code, message) in self.inner.drain_errors() {
            let obj = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("code"), &JsValue::from_str(&code));
            let _ = js_sys::Reflect::set(
                &obj,
                &JsValue::from_str("message"),
                &JsValue::from_str(&message),
            );
            out.push(&obj);
        }
        out
    }

    pub fn destroy(self) {
        // drop
    }
}
