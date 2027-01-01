use super::{Buffer, ComputePipeline, Device, Filter, WeakDevice};
use crate::{
    get_error,
    gpu::{
        BufferBinding, BufferRegion, GraphicsPipeline, IndexElementSize, LoadOp, StoreOp, Texture,
        TextureRegion, TextureSamplerBinding, TextureTransferInfo, TransferBufferLocation,
    },
    pixels::{Color, FColor},
    rect::Rect,
    Error,
};
use std::{cell::Cell, marker::PhantomData, sync::Arc};
use sys::gpu::{
    SDL_AcquireGPUSwapchainTexture, SDL_BindGPUFragmentSamplers, SDL_BindGPUIndexBuffer,
    SDL_BindGPUVertexBuffers, SDL_BindGPUVertexSamplers, SDL_DrawGPUIndexedPrimitives,
    SDL_GPUBlitInfo, SDL_GPUBufferBinding, SDL_GPUColorTargetInfo, SDL_GPUCommandBuffer,
    SDL_GPUComputePass, SDL_GPUCopyPass, SDL_GPUDepthStencilTargetInfo, SDL_GPUFence,
    SDL_GPUFilter, SDL_GPURenderPass, SDL_GPUTextureSamplerBinding, SDL_PushGPUComputeUniformData,
    SDL_PushGPUFragmentUniformData, SDL_PushGPUVertexUniformData, SDL_QueryGPUFence,
    SDL_ReleaseGPUFence, SDL_UploadToGPUBuffer, SDL_UploadToGPUTexture,
    SDL_WaitAndAcquireGPUSwapchainTexture,
};

/// Manages the raw `SDL_GPUFence` pointer and releases it on drop
struct FenceContainer {
    raw: *mut SDL_GPUFence,
    device: WeakDevice,
}
impl Drop for FenceContainer {
    fn drop(&mut self) {
        if let Some(device) = self.device.upgrade() {
            unsafe { SDL_ReleaseGPUFence(device.raw(), self.raw) }
        }
    }
}

pub struct Fence {
    inner: Arc<FenceContainer>,
}
impl Fence {
    pub(super) fn new(device: &Device, raw_fence: *mut SDL_GPUFence) -> Self {
        Self {
            inner: Arc::new(FenceContainer {
                raw: raw_fence,
                device: device.weak(),
            }),
        }
    }

    #[inline]
    pub fn raw(&self) -> *mut SDL_GPUFence {
        self.inner.raw
    }

    #[doc(alias = "SDL_QueryGPUFence")]
    pub fn query(&self, device: &Device) -> bool {
        unsafe { SDL_QueryGPUFence(device.raw(), self.inner.raw) }
    }
}

/// The pass that a command buffer is currently recording.
#[derive(Clone, Copy)]
enum ActivePass {
    Render(*mut SDL_GPURenderPass),
    Copy(*mut SDL_GPUCopyPass),
    Compute(*mut SDL_GPUComputePass),
}

/// Records GPU work, and hands it to the GPU with [`submit`](Self::submit).
///
/// Only one pass can be in progress at a time. Passes borrow the command
/// buffer, so it can't be submitted before they have ended:
///
/// ```compile_fail,E0505
/// # use sdl3::gpu::Device;
/// # fn f(device: &Device) -> Result<(), sdl3::Error> {
/// let command_buffer = device.acquire_command_buffer()?;
/// let copy_pass = device.begin_copy_pass(&command_buffer)?;
/// command_buffer.submit()?;
/// device.end_copy_pass(copy_pass);
/// # Ok(())
/// # }
/// ```
pub struct CommandBuffer {
    pub(super) inner: *mut SDL_GPUCommandBuffer,
    // SDL only checks for overlapping passes when the device is in debug mode.
    active_pass: Cell<Option<ActivePass>>,
    _device: Device, // keeps the device, which frees its command buffers, alive
}
impl CommandBuffer {
    pub(super) fn new(inner: *mut SDL_GPUCommandBuffer, device: Device) -> Self {
        Self {
            inner,
            active_pass: Cell::new(None),
            _device: device,
        }
    }

    pub(super) fn check_no_active_pass(&self) -> Result<(), Error> {
        if self.active_pass.get().is_some() {
            Err(Error(
                "another pass is still in progress on this command buffer".to_owned(),
            ))
        } else {
            Ok(())
        }
    }

    /// Ends the pass in progress, if there is one.
    fn end_active_pass(&self) {
        // SAFETY: the pointer came from the matching SDL_BeginGPU*Pass call on
        // this command buffer, and `take` makes sure it's only ended once.
        match self.active_pass.take() {
            Some(ActivePass::Render(pass)) => unsafe { sys::gpu::SDL_EndGPURenderPass(pass) },
            Some(ActivePass::Copy(pass)) => unsafe { sys::gpu::SDL_EndGPUCopyPass(pass) },
            Some(ActivePass::Compute(pass)) => unsafe { sys::gpu::SDL_EndGPUComputePass(pass) },
            None => {}
        }
    }

    #[inline]
    pub fn raw(&self) -> *mut SDL_GPUCommandBuffer {
        self.inner
    }

    #[doc(alias = "SDL_PushGPUVertexUniformData")]
    pub fn push_vertex_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            SDL_PushGPUVertexUniformData(
                self.raw(),
                slot_index,
                (data as *const T) as *const std::ffi::c_void,
                size_of::<T>() as u32,
            )
        }
    }

    #[doc(alias = "SDL_PushGPUFragmentUniformData")]
    pub fn push_fragment_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            SDL_PushGPUFragmentUniformData(
                self.raw(),
                slot_index,
                (data as *const T) as *const std::ffi::c_void,
                size_of::<T>() as u32,
            )
        }
    }

    #[doc(alias = "SDL_PushGPUComputeUniformData")]
    pub fn push_compute_uniform_data<T: Sized>(&self, slot_index: u32, data: &T) {
        unsafe {
            SDL_PushGPUComputeUniformData(
                self.raw(),
                slot_index,
                (data as *const T) as *const std::ffi::c_void,
                size_of::<T>() as u32,
            )
        }
    }

    #[doc(alias = "SDL_WaitAndAcquireGPUSwapchainTexture")]
    pub fn wait_and_acquire_swapchain_texture<'a>(
        &'a self,
        w: &crate::video::Window,
    ) -> Result<Option<Texture<'a>>, Error> {
        self.check_no_active_pass()?;
        let mut swapchain = std::ptr::null_mut();
        let mut width = 0;
        let mut height = 0;
        let success = unsafe {
            SDL_WaitAndAcquireGPUSwapchainTexture(
                self.inner,
                w.raw(),
                &mut swapchain,
                &mut width,
                &mut height,
            )
        };
        if success {
            if swapchain.is_null() {
                Ok(None)
            } else {
                Ok(Some(Texture::new_sdl_managed(swapchain, width, height)))
            }
        } else {
            Err(get_error())
        }
    }

    /// Try to acquire the swapchain texture without waiting. This may return `None` if all the swapchains allocated by
    /// your GPU driver are already in use.
    ///
    /// To guarantee there is a swapchain available, you can either use
    /// [`wait_and_acquire_swapchain_texture`](Self::wait_and_acquire_swapchain_texture), or
    /// submit your command buffer with a fence:
    ///
    /// ```no_run
    /// # use sdl3::gpu::{Device, ShaderFormat};
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let sdl = sdl3::init()?;
    /// # let video = sdl.video()?;
    /// # let device = Device::new(&video, ShaderFormat::INVALID, true)?;
    /// # let command_buffer = device.acquire_command_buffer()?;
    /// let fence = command_buffer.submit_and_acquire_fence(&device)?;
    /// device.wait_fences(true, &[fence])?;
    /// # Ok(())
    /// # }
    /// ```
    #[doc(alias = "SDL_AcquireGPUSwapchainTexture")]
    pub fn acquire_swapchain_texture<'a>(
        &'a self,
        w: &crate::video::Window,
    ) -> Result<Option<Texture<'a>>, Error> {
        self.check_no_active_pass()?;
        let mut swapchain = std::ptr::null_mut();
        let mut width = 0;
        let mut height = 0;
        let success = unsafe {
            SDL_AcquireGPUSwapchainTexture(
                self.inner,
                w.raw(),
                &mut swapchain,
                &mut width,
                &mut height,
            )
        };
        if success {
            if swapchain.is_null() {
                Ok(None)
            } else {
                Ok(Some(Texture::new_sdl_managed(swapchain, width, height)))
            }
        } else {
            Err(get_error())
        }
    }

    /// # Panics
    ///
    /// If a pass is in progress on this command buffer.
    #[doc(alias = "SDL_BlitGPUTexture")]
    #[track_caller]
    pub fn blit_texture(&self, blit_info: BlitInfo) {
        assert!(
            self.active_pass.get().is_none(),
            "can't blit while a pass is in progress"
        );
        unsafe {
            sys::gpu::SDL_BlitGPUTexture(self.inner, &blit_info.inner);
        }
    }

    #[doc(alias = "SDL_SubmitGPUCommandBuffer")]
    pub fn submit(self) -> Result<(), Error> {
        // A pass that was leaked with `mem::forget` is still in progress.
        self.end_active_pass();
        if unsafe { sys::gpu::SDL_SubmitGPUCommandBuffer(self.inner) } {
            Ok(())
        } else {
            Err(get_error())
        }
    }

    #[doc(alias = "SDL_SubmitGPUCommandBufferAndAcquireFence")]
    pub fn submit_and_acquire_fence(self, device: &Device) -> Result<Fence, Error> {
        // A pass that was leaked with `mem::forget` is still in progress.
        self.end_active_pass();
        let fence_raw = unsafe { sys::gpu::SDL_SubmitGPUCommandBufferAndAcquireFence(self.inner) };
        if fence_raw.is_null() {
            Err(get_error())
        } else {
            Ok(Fence::new(device, fence_raw))
        }
    }

    #[doc(alias = "SDL_CancelGPUCommandBuffer")]
    pub fn cancel(self) {
        // A pass that was leaked with `mem::forget` is still in progress.
        self.end_active_pass();
        unsafe {
            sys::gpu::SDL_CancelGPUCommandBuffer(self.inner);
        }
    }
}

#[repr(C)]
#[derive(Default)]
pub struct DepthStencilTargetInfo<'a> {
    pub(super) inner: SDL_GPUDepthStencilTargetInfo,
    _phantom: PhantomData<&'a ()>,
}
impl<'a> DepthStencilTargetInfo<'a> {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        self
    }

    pub fn with_clear_depth(mut self, clear_depth: f32) -> Self {
        self.inner.clear_depth = clear_depth;
        self
    }

    pub fn with_load_op(mut self, value: LoadOp) -> Self {
        self.inner.load_op = value.into();
        self
    }

    pub fn with_store_op(mut self, value: StoreOp) -> Self {
        self.inner.store_op = value.into();
        self
    }

    pub fn with_stencil_load_op(mut self, value: LoadOp) -> Self {
        self.inner.stencil_load_op = value.into();
        self
    }

    pub fn with_stencil_store_op(mut self, value: StoreOp) -> Self {
        self.inner.stencil_store_op = value.into();
        self
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        self
    }

    pub fn with_clear_stencil(mut self, clear_stencil: u8) -> Self {
        self.inner.clear_stencil = clear_stencil;
        self
    }
}

/// A color target for [`Device::begin_render_pass`](crate::gpu::Device::begin_render_pass).
///
/// Borrows the textures it points at, so they can't be released while the
/// info is still around:
///
/// ```compile_fail,E0597
/// # use sdl3::gpu::{ColorTargetInfo, Device, TextureCreateInfo};
/// # fn f(device: &Device) {
/// let info = {
///     let texture = device.create_texture(TextureCreateInfo::new()).unwrap();
///     ColorTargetInfo::default().with_texture(&texture)
/// };
/// # let _ = info;
/// # }
/// ```
#[repr(C)]
#[derive(Default)]
pub struct ColorTargetInfo<'a> {
    pub(super) inner: SDL_GPUColorTargetInfo,
    _phantom: PhantomData<&'a ()>,
}
impl<'a> ColorTargetInfo<'a> {
    pub fn with_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.texture = texture.raw();
        self
    }
    pub fn with_load_op(mut self, value: LoadOp) -> Self {
        self.inner.load_op = value.into();
        self
    }
    pub fn with_store_op(mut self, value: StoreOp) -> Self {
        self.inner.store_op = value.into();
        self
    }
    pub fn with_clear_color(mut self, value: Color) -> Self {
        self.inner.clear_color.r = (value.r as f32) / 255.0;
        self.inner.clear_color.g = (value.g as f32) / 255.0;
        self.inner.clear_color.b = (value.b as f32) / 255.0;
        self.inner.clear_color.a = (value.a as f32) / 255.0;
        self
    }

    /// The texture that a multisampled color target is resolved into when
    /// the store op is [`StoreOp::Resolve`] or [`StoreOp::ResolveAndStore`].
    /// Must have a sample count of 1.
    #[doc(alias = "SDL_GPUColorTargetInfo::resolve_texture")]
    pub fn with_resolve_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.resolve_texture = texture.raw();
        self
    }

    /// The mip level of the resolve texture to write to.
    #[doc(alias = "SDL_GPUColorTargetInfo::resolve_mip_level")]
    pub fn with_resolve_mip_level(mut self, mip_level: u32) -> Self {
        self.inner.resolve_mip_level = mip_level;
        self
    }

    /// The layer index of the resolve texture to write to.
    #[doc(alias = "SDL_GPUColorTargetInfo::resolve_layer")]
    pub fn with_resolve_layer(mut self, layer: u32) -> Self {
        self.inner.resolve_layer = layer;
        self
    }

    /// True cycles the resolve texture if it is already bound.
    #[doc(alias = "SDL_GPUColorTargetInfo::cycle_resolve_texture")]
    pub fn with_cycle_resolve_texture(mut self, cycle: bool) -> Self {
        self.inner.cycle_resolve_texture = cycle;
        self
    }
}

#[repr(C)]
#[derive(Default)]
pub struct BlitInfo<'a> {
    inner: SDL_GPUBlitInfo,
    _phantom: PhantomData<&'a ()>,
}
impl<'a> BlitInfo<'a> {
    pub fn with_source_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.source.texture = texture.raw();
        self
    }

    pub fn with_source_mip(mut self, mip_level: u32) -> Self {
        self.inner.source.mip_level = mip_level;
        self
    }

    pub fn with_source_region(
        mut self,
        layer_or_depth: u32,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Self {
        self.inner.source.layer_or_depth_plane = layer_or_depth;
        self.inner.source.x = x;
        self.inner.source.y = y;
        self.inner.source.w = width;
        self.inner.source.h = height;
        self
    }

    pub fn with_destination_texture(mut self, texture: &'a Texture<'_>) -> Self {
        self.inner.destination.texture = texture.raw();
        self
    }

    pub fn with_destination_mip(mut self, mip_level: u32) -> Self {
        self.inner.destination.mip_level = mip_level;
        self
    }

    pub fn with_destination_region(
        mut self,
        layer_or_depth: u32,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Self {
        self.inner.destination.layer_or_depth_plane = layer_or_depth;
        self.inner.destination.x = x;
        self.inner.destination.y = y;
        self.inner.destination.w = width;
        self.inner.destination.h = height;
        self
    }

    pub fn with_load_op(mut self, load_op: LoadOp) -> Self {
        self.inner.load_op = load_op.into();
        self
    }

    pub fn with_clear_color(mut self, clear_color: Color) -> Self {
        self.inner.clear_color.r = (clear_color.r as f32) / 255.0;
        self.inner.clear_color.g = (clear_color.g as f32) / 255.0;
        self.inner.clear_color.b = (clear_color.b as f32) / 255.0;
        self.inner.clear_color.a = (clear_color.a as f32) / 255.0;
        self
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.inner.filter = SDL_GPUFilter(filter as i32);
        self
    }

    pub fn with_cycle(mut self, cycle: bool) -> Self {
        self.inner.cycle = cycle;
        self
    }
}

/// Records draw calls. Created by [`Device::begin_render_pass`].
///
/// The pass ends when this is dropped.
pub struct RenderPass<'c> {
    pub(super) inner: *mut SDL_GPURenderPass,
    command_buffer: &'c CommandBuffer,
}
impl Drop for RenderPass<'_> {
    #[doc(alias = "SDL_EndGPURenderPass")]
    fn drop(&mut self) {
        self.command_buffer.end_active_pass();
    }
}
impl<'c> RenderPass<'c> {
    /// `inner` must be a pass that was just started on `command_buffer`.
    pub(super) fn new(inner: *mut SDL_GPURenderPass, command_buffer: &'c CommandBuffer) -> Self {
        command_buffer
            .active_pass
            .set(Some(ActivePass::Render(inner)));
        Self {
            inner,
            command_buffer,
        }
    }

    #[inline]
    pub fn raw(&self) -> *mut SDL_GPURenderPass {
        self.inner
    }

    #[doc(alias = "SDL_BindGPUGraphicsPipeline")]
    pub fn bind_graphics_pipeline(&self, pipeline: &GraphicsPipeline) {
        unsafe { sys::gpu::SDL_BindGPUGraphicsPipeline(self.inner, pipeline.raw()) }
    }

    #[doc(alias = "SDL_BindGPUVertexBuffers")]
    pub fn bind_vertex_buffers(&self, first_slot: u32, bindings: &[BufferBinding]) {
        unsafe {
            SDL_BindGPUVertexBuffers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *mut SDL_GPUBufferBinding,
                bindings.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUVertexSamplers")]
    pub fn bind_vertex_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            SDL_BindGPUVertexSamplers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *const SDL_GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
    }

    #[doc(alias = "SDL_BindGPUVertexStorageBuffers")]
    pub fn bind_vertex_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let buffer_handles = storage_buffers.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUVertexStorageBuffers(
                self.inner,
                first_slot,
                buffer_handles.as_ptr(),
                buffer_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUVertexStorageTextures")]
    pub fn bind_vertex_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let texture_handles = storage_textures.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUVertexStorageTextures(
                self.inner,
                first_slot,
                texture_handles.as_ptr(),
                texture_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUIndexBuffer")]
    pub fn bind_index_buffer(&self, binding: &BufferBinding, index_element_size: IndexElementSize) {
        unsafe { SDL_BindGPUIndexBuffer(self.raw(), &binding.inner, index_element_size.into()) }
    }

    #[doc(alias = "SDL_BindGPUFragmentSamplers")]
    pub fn bind_fragment_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            SDL_BindGPUFragmentSamplers(
                self.raw(),
                first_slot,
                bindings.as_ptr() as *const SDL_GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
    }

    #[doc(alias = "SDL_BindGPUFragmentStorageBuffers")]
    pub fn bind_fragment_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let buffer_handles = storage_buffers.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUFragmentStorageBuffers(
                self.inner,
                first_slot,
                buffer_handles.as_ptr(),
                buffer_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUFragmentStorageTextures")]
    pub fn bind_fragment_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let texture_handles = storage_textures.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUFragmentStorageTextures(
                self.inner,
                first_slot,
                texture_handles.as_ptr(),
                texture_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_DrawGPUIndexedPrimitives")]
    pub fn draw_indexed_primitives(
        &self,
        num_indices: u32,
        num_instances: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        unsafe {
            SDL_DrawGPUIndexedPrimitives(
                self.raw(),
                num_indices,
                num_instances,
                first_index,
                vertex_offset,
                first_instance,
            );
        }
    }

    #[doc(alias = "SDL_DrawGPUPrimitives")]
    pub fn draw_primitives(
        &self,
        num_vertices: usize,
        num_instances: usize,
        first_vertex: usize,
        first_instance: usize,
    ) {
        unsafe {
            sys::gpu::SDL_DrawGPUPrimitives(
                self.inner,
                num_vertices as u32,
                num_instances as u32,
                first_vertex as u32,
                first_instance as u32,
            );
        }
    }

    #[doc(alias = "SDL_SetGPUScissor")]
    pub fn set_scissor(&self, scissor: Rect) {
        unsafe { sys::gpu::SDL_SetGPUScissor(self.inner, scissor.raw()) }
    }

    #[doc(alias = "SDL_SetGPUBlendConstants")]
    pub fn set_blend_constants(&self, color: Color) {
        let color = FColor::from(color);
        unsafe { sys::gpu::SDL_SetGPUBlendConstants(self.inner, color.raw()) }
    }
}

/// Records uploads to buffers and textures. Created by
/// [`Device::begin_copy_pass`].
///
/// The pass ends when this is dropped.
pub struct CopyPass<'c> {
    pub(super) inner: *mut SDL_GPUCopyPass,
    command_buffer: &'c CommandBuffer,
}
impl Drop for CopyPass<'_> {
    #[doc(alias = "SDL_EndGPUCopyPass")]
    fn drop(&mut self) {
        self.command_buffer.end_active_pass();
    }
}
impl<'c> CopyPass<'c> {
    /// `inner` must be a pass that was just started on `command_buffer`.
    pub(super) fn new(inner: *mut SDL_GPUCopyPass, command_buffer: &'c CommandBuffer) -> Self {
        command_buffer
            .active_pass
            .set(Some(ActivePass::Copy(inner)));
        Self {
            inner,
            command_buffer,
        }
    }

    #[inline]
    pub fn raw(&self) -> *mut SDL_GPUCopyPass {
        self.inner
    }

    #[doc(alias = "SDL_UploadToGPUBuffer")]
    pub fn upload_to_gpu_buffer(
        &self,
        transfer_buf_location: TransferBufferLocation,
        buffer_region: BufferRegion,
        cycle: bool,
    ) {
        unsafe {
            SDL_UploadToGPUBuffer(
                self.raw(),
                &transfer_buf_location.inner,
                &buffer_region.inner,
                cycle,
            )
        }
    }

    /// # Panics
    ///
    /// If `destination` has no texture, or its mip level, layer or extent
    /// fall outside the texture.
    #[doc(alias = "SDL_UploadToGPUTexture")]
    #[track_caller]
    pub fn upload_to_gpu_texture(
        &self,
        source: TextureTransferInfo,
        destination: TextureRegion,
        cycle: bool,
    ) {
        destination.assert_in_bounds();
        unsafe { SDL_UploadToGPUTexture(self.raw(), &source.inner, &destination.inner, cycle) }
    }
}

/// Records compute dispatches. Created by [`Device::begin_compute_pass`].
///
/// The pass ends when this is dropped.
pub struct ComputePass<'c> {
    pub(super) inner: *mut SDL_GPUComputePass,
    command_buffer: &'c CommandBuffer,
}
impl Drop for ComputePass<'_> {
    #[doc(alias = "SDL_EndGPUComputePass")]
    fn drop(&mut self) {
        self.command_buffer.end_active_pass();
    }
}
impl<'c> ComputePass<'c> {
    /// `inner` must be a pass that was just started on `command_buffer`.
    pub(super) fn new(inner: *mut SDL_GPUComputePass, command_buffer: &'c CommandBuffer) -> Self {
        command_buffer
            .active_pass
            .set(Some(ActivePass::Compute(inner)));
        Self {
            inner,
            command_buffer,
        }
    }

    #[inline]
    pub fn raw(&self) -> *mut SDL_GPUComputePass {
        self.inner
    }

    #[doc(alias = "SDL_BindGPUComputePipeline")]
    pub fn bind_compute_pipeline(&self, pipeline: &ComputePipeline) {
        unsafe { sys::gpu::SDL_BindGPUComputePipeline(self.inner, pipeline.raw()) }
    }

    #[doc(alias = "SDL_BindGPUComputeStorageBuffers")]
    pub fn bind_compute_storage_buffers(&self, first_slot: u32, storage_buffers: &[Buffer]) {
        let buffer_handles = storage_buffers.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUComputeStorageBuffers(
                self.inner,
                first_slot,
                buffer_handles.as_ptr(),
                buffer_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUComputeStorageTextures")]
    pub fn bind_compute_storage_textures(&self, first_slot: u32, storage_textures: &[Texture]) {
        let texture_handles = storage_textures.iter().map(|x| x.raw()).collect::<Vec<_>>();
        unsafe {
            sys::gpu::SDL_BindGPUComputeStorageTextures(
                self.inner,
                first_slot,
                texture_handles.as_ptr(),
                texture_handles.len() as u32,
            )
        }
    }

    #[doc(alias = "SDL_BindGPUComputeSamplers")]
    pub fn bind_compute_samplers(&self, first_slot: u32, bindings: &[TextureSamplerBinding]) {
        unsafe {
            sys::gpu::SDL_BindGPUComputeSamplers(
                self.inner,
                first_slot,
                bindings.as_ptr() as *const SDL_GPUTextureSamplerBinding,
                bindings.len() as u32,
            );
        }
    }

    #[doc(alias = "SDL_DispatchGPUCompute")]
    pub fn dispatch(&self, groupcount_x: u32, groupcount_y: u32, groupcount_z: u32) {
        unsafe {
            sys::gpu::SDL_DispatchGPUCompute(self.inner, groupcount_x, groupcount_y, groupcount_z)
        }
    }
}
