//! Two presented planes as one image: the console's display puts the second
//! (the interface) over the first (the scene), each scaled to the screen.
//! Grand Theft Auto VI presents so on Series S.
//!
//! From the upstream fork (641835a4, 581b0cb9). Only with
//! `VICTORY_PLANES=1` ([`on`]); else the first plane is shown alone, as before.

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, s};

use crate::host::Host;

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=1, b0, visibility=SHADER_VISIBILITY_PIXEL), DescriptorTable(SRV(t0, numDescriptors=2), visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
cbuffer Tone : register(b0) { float sharpen; };
Texture2D<float4> scene : register(t0);
Texture2D<float4> over : register(t1);
SamplerState smooth_ : register(s0);
struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };
[RootSignature(RS)]
V vs(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
[RootSignature(RS)]
float4 ps(V v) : SV_Target {
    float4 s = scene.SampleLevel(smooth_, v.uv, 0);
    if (sharpen > 0.0) {
        uint sw, sh;
        scene.GetDimensions(sw, sh);
        float2 px = 1.0 / max(float2(sw, sh), 1.0);
        // Authentic 9-tap (3x3) AMD FidelityFX CAS:
        // a b c
        // d e f
        // g h i
        float3 e = s.rgb;
        float3 a = scene.SampleLevel(smooth_, v.uv + float2(-px.x, -px.y), 0).rgb;
        float3 b = scene.SampleLevel(smooth_, v.uv + float2( 0.0,  -px.y), 0).rgb;
        float3 c = scene.SampleLevel(smooth_, v.uv + float2( px.x, -px.y), 0).rgb;
        float3 d = scene.SampleLevel(smooth_, v.uv + float2(-px.x,  0.0 ), 0).rgb;
        float3 f = scene.SampleLevel(smooth_, v.uv + float2( px.x,  0.0 ), 0).rgb;
        float3 g = scene.SampleLevel(smooth_, v.uv + float2(-px.x,  px.y), 0).rgb;
        float3 h = scene.SampleLevel(smooth_, v.uv + float2( 0.0,   px.y), 0).rgb;
        float3 i = scene.SampleLevel(smooth_, v.uv + float2( px.x,  px.y), 0).rgb;
        // Soft min/max blending 5-tap cross and full 3x3 ring eliminates
        // diagonal stairstepping and halos on high-contrast silhouettes.
        float3 mn5 = min(min(d, e), min(f, min(b, h)));
        float3 mn9 = min(mn5, min(min(a, c), min(g, i)));
        float3 mn = 0.5 * (mn5 + mn9);
        float3 mx5 = max(max(d, e), max(f, max(b, h)));
        float3 mx9 = max(mx5, max(max(a, c), max(g, i)));
        float3 mx = 0.5 * (mx5 + mx9);
        float3 amp = sqrt(saturate(min(mn, 1.0 - mx) / max(mx, 1e-4)));
        // Peak lobe follows FidelityFX CAS (-1/8 at 0.0 up to -1/4.5 at 1.5).
        float t = saturate(sharpen / 1.5);
        float peak = -1.0 / lerp(8.0, 4.5, t);
        float3 w = amp * peak * saturate(sharpen * 1.25);
        s.rgb = saturate((e + (b + d + f + h) * w) / (1.0 + 4.0 * w));
    }
    float4 o = over.SampleLevel(smooth_, v.uv, 0);
    return float4(saturate(o.rgb + s.rgb * (1 - saturate(o.a))), 1);
}
"#;

fn parse_sharpen(val: &str) -> f32 {
    val.trim()
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .map_or(0.0, |v| v.clamp(0.0, 3.0))
}

/// Sharpening set while the title runs: the line `@sharpen=<0..3>` of the
/// skip file (0: off); NaN bits: none given, `VICTORY_SHARPEN` holds.
static LIVE_SHARPEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(f32::NAN.to_bits());

/// Takes the line `@sharpen=<0..3>` of the skip file.
pub(crate) fn read_live(text: &str) {
    let v = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("@sharpen=")?.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && (0.0..=3.0).contains(v))
        .unwrap_or(f32::NAN);
    LIVE_SHARPEN.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// Optional 9-tap AMD FidelityFX CAS sharpening (`VICTORY_SHARPEN`, e.g. `0.95`;
/// `0` / unset disables; `@sharpen=` in the skip file overrides it live).
fn sharpen_constant() -> u32 {
    let live = f32::from_bits(LIVE_SHARPEN.load(std::sync::atomic::Ordering::Relaxed));
    if live.is_finite() {
        return live.to_bits();
    }
    static SHARP: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *SHARP.get_or_init(|| {
        let sharp = parse_sharpen(&std::env::var("VICTORY_SHARPEN").unwrap_or_default());
        if sharp > 0.0 {
            tracing::info!(sharp, "display composer CAS 9-tap sharpening active (VICTORY_SHARPEN)");
        }
        sharp.to_bits()
    })
}

/// Whether a second presented plane is composed over the first
/// (`VICTORY_PLANES`; on by default, `0` turns it off). It acts only when
/// the title presents a second plane (the Series S profile does; Series X
/// presents one), so the default costs nothing elsewhere.
pub(crate) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PLANES").is_none_or(|v| v != "0"))
}

/// Live `@ui_plane_fallback=0|1` / `VICTORY_UI_PLANE_FALLBACK` (default ON):
/// when two-plane composition cannot run directly (unsupported plane view,
/// `DENY_SHADER_RESOURCE`, or composer build/record failure), draw the UI
/// overlay directly over the copied scene instead of dropping it.
pub(crate) fn ui_plane_fallback_on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_UI_PLANE_FALLBACK") {
        return on;
    }
    static ENV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let env_on = *ENV.get_or_init(|| {
        crate::switch::env_override("VICTORY_UI_PLANE_FALLBACK").unwrap_or(true)
    });
    crate::switch::live_or(crate::switch::LiveFlag::UiPlaneFallback, env_on)
}

const SOURCE_OVER: &str = r#"
#define RS_OVER "DescriptorTable(SRV(t0, numDescriptors=1), visibility=SHADER_VISIBILITY_PIXEL), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP)"
Texture2D<float4> over : register(t0);
SamplerState smooth_ : register(s0);
struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };
[RootSignature(RS_OVER)]
V vs_over(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}
[RootSignature(RS_OVER)]
float4 ps_over(V v) : SV_Target {
    float4 o = over.SampleLevel(smooth_, v.uv, 0);
    return float4(saturate(o.rgb), saturate(o.a));
}
"#;

fn compile_src(source: &str, entry: PCSTR, target: PCSTR) -> windows::core::Result<ID3DBlob> {
    let mut code: Option<ID3DBlob> = None;
    // SAFETY: source and names live through the call; out pointer is ours.
    unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            s!("compose_over"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            None,
        )?;
    }
    code.ok_or_else(windows::core::Error::empty)
}

/// Fallback single-plane UI painter: blends the overlay plane directly onto
/// the scene already copied into the back buffer using premultiplied alpha
/// hardware blending (`ONE`, `INV_SRC_ALPHA`). Works even when the base plane
/// cannot be bound as SRV, when the primary CAS composer fails, or when the
/// overlay carries `DENY_SHADER_RESOURCE` (via a cached SRV-capable scratch copy).
pub(crate) struct OverlayBlit {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    views: Vec<ID3D12DescriptorHeap>,
    step: u32,
    scratch: Option<(ID3D12Resource, u64, u32, DXGI_FORMAT)>,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for OverlayBlit {}
// SAFETY: as above.
unsafe impl Sync for OverlayBlit {}

impl OverlayBlit {
    pub(crate) fn new(host: &Host, format: DXGI_FORMAT) -> windows::core::Result<Self> {
        let (vs, ps) = (
            compile_src(SOURCE_OVER, s!("vs_over"), s!("vs_5_0"))?,
            compile_src(SOURCE_OVER, s!("ps_over"), s!("ps_5_0"))?,
        );
        // SAFETY: shader blobs stay alive through PSO creation.
        unsafe {
            let bytes = |b: &ID3DBlob| {
                std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize())
            };
            let device = &host.device;
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes(&vs))?;
            let code = |b: &ID3DBlob| D3D12_SHADER_BYTECODE {
                pShaderBytecode: b.GetBufferPointer(),
                BytecodeLength: b.GetBufferSize(),
            };
            let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                VS: code(&vs),
                PS: code(&ps),
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                ..Default::default()
            };
            desc.RTVFormats[0] = format;
            let rt = &mut desc.BlendState.RenderTarget[0];
            rt.BlendEnable = true.into();
            rt.SrcBlend = D3D12_BLEND_ONE;
            rt.DestBlend = D3D12_BLEND_INV_SRC_ALPHA;
            rt.BlendOp = D3D12_BLEND_OP_ADD;
            rt.SrcBlendAlpha = D3D12_BLEND_ONE;
            rt.DestBlendAlpha = D3D12_BLEND_INV_SRC_ALPHA;
            rt.BlendOpAlpha = D3D12_BLEND_OP_ADD;
            rt.RenderTargetWriteMask = D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
            let pso = device.CreateGraphicsPipelineState(&desc)?;
            Ok(Self {
                root,
                pso,
                views: Vec::new(),
                step: device
                    .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
                scratch: None,
            })
        }
    }

    fn ensure_scratch(
        &mut self,
        host: &Host,
        width: u64,
        height: u32,
        format: DXGI_FORMAT,
    ) -> windows::core::Result<ID3D12Resource> {
        if let Some((res, w, h, f)) = &self.scratch
            && *w == width
            && *h == height
            && *f == format
        {
            return Ok(res.clone());
        }
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: width,
            Height: height,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Flags: D3D12_RESOURCE_FLAG_NONE,
            ..Default::default()
        };
        let mut resource: Option<ID3D12Resource> = None;
        // SAFETY: standard committed default-heap Texture2D for SRV fallback copy.
        unsafe {
            host.device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_DEFAULT,
                    ..Default::default()
                },
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                None,
                &mut resource,
            )?;
        }
        let res = resource.ok_or_else(windows::core::Error::empty)?;
        self.scratch = Some((res.clone(), width, height, format));
        Ok(res)
    }

    /// Alpha-blends `over` directly onto `back` (which must already be in
    /// `RENDER_TARGET` state and contain the copied scene). Returns `over` to
    /// `over_state`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record(
        &mut self,
        host: &Host,
        slot: usize,
        list: &ID3D12GraphicsCommandList,
        over: &ID3D12Resource,
        over_desc: &D3D12_RESOURCE_DESC,
        over_state: D3D12_RESOURCE_STATES,
        srv_fmt: DXGI_FORMAT,
        needs_copy: bool,
        back: &ID3D12Resource,
        (width, height): (u32, u32),
    ) -> windows::core::Result<Option<ID3D12Resource>> {
        while self.views.len() <= slot {
            let heap = unsafe {
                host.device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                        NumDescriptors: 1,
                        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        NodeMask: 0,
                    })?
            };
            self.views.push(heap);
        }
        let copied = if needs_copy {
            let scratch = self.ensure_scratch(host, over_desc.Width, over_desc.Height, srv_fmt)?;
            // SAFETY: open command list, live resources; subresource 0 matches dimensions & format.
            unsafe {
                let mut pre = Vec::with_capacity(2);
                if over_state != D3D12_RESOURCE_STATE_COPY_SOURCE {
                    pre.push(crate::host::transition(
                        over,
                        over_state,
                        D3D12_RESOURCE_STATE_COPY_SOURCE,
                    ));
                }
                pre.push(crate::host::transition(
                    &scratch,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                ));
                list.ResourceBarrier(&pre);
                let dst = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&scratch),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                };
                let src = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(over),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
                };
                list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
                let mut post = Vec::with_capacity(2);
                if over_state != D3D12_RESOURCE_STATE_COPY_SOURCE {
                    post.push(crate::host::transition(
                        over,
                        D3D12_RESOURCE_STATE_COPY_SOURCE,
                        over_state,
                    ));
                }
                post.push(crate::host::transition(
                    &scratch,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                ));
                list.ResourceBarrier(&post);
            }
            Some(scratch)
        } else {
            None
        };
        let src_tex = copied.as_ref().unwrap_or(over);
        let views = &self.views[slot];
        // SAFETY: open command list, valid descriptor heap slot, live resources.
        unsafe {
            if copied.is_none() && over_state != D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE {
                list.ResourceBarrier(&[crate::host::transition(
                    over,
                    over_state,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                )]);
            }
            let (cpu, gpu) = (
                views.GetCPUDescriptorHandleForHeapStart(),
                views.GetGPUDescriptorHandleForHeapStart(),
            );
            let _ = self.step;
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: srv_fmt,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_RESOURCE_VIEW_MAPPING_CONST,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_SRV {
                        MipLevels: 1,
                        ..Default::default()
                    },
                },
            };
            host.device
                .CreateShaderResourceView(Some(src_tex), Some(&desc), cpu);
            let rtv = host.rtv(Some(back), None);
            list.OMSetRenderTargets(1, Some(&rtv), false, None);
            list.SetDescriptorHeaps(&[Some(views.clone())]);
            list.SetGraphicsRootSignature(&self.root);
            list.SetPipelineState(&self.pso);
            list.SetGraphicsRootDescriptorTable(0, gpu);
            list.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            );
            list.RSSetViewports(&[D3D12_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]);
            list.RSSetScissorRects(&[windows::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            }]);
            list.DrawInstanced(3, 1, 0, 0);
            if copied.is_none() && over_state != D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE {
                list.ResourceBarrier(&[crate::host::transition(
                    over,
                    D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                    over_state,
                )]);
            }
        }
        Ok(copied)
    }
}

const D3D12_DEFAULT_SHADER_RESOURCE_VIEW_MAPPING_CONST: u32 =
    D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;

pub(crate) struct Composer {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    views: Vec<ID3D12DescriptorHeap>,
    step: u32,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Composer {}
// SAFETY: as above.
unsafe impl Sync for Composer {}

fn compile(entry: PCSTR, target: PCSTR) -> windows::core::Result<ID3DBlob> {
    let mut code: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; the out pointer is
    // ours.
    unsafe {
        D3DCompile(
            SOURCE.as_ptr().cast(),
            SOURCE.len(),
            s!("compose"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            None,
        )?;
    }
    code.ok_or_else(windows::core::Error::empty)
}

impl Composer {
    pub(crate) fn new(host: &Host, format: DXGI_FORMAT) -> windows::core::Result<Self> {
        let (vs, ps) = (
            compile(s!("vs"), s!("vs_5_1"))?,
            compile(s!("ps"), s!("ps_5_1"))?,
        );
        // SAFETY: the blobs' own bytes, alive through the calls.
        unsafe {
            let bytes = |b: &ID3DBlob| {
                std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize())
            };
            let device = &host.device;
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes(&vs))?;
            let code = |b: &ID3DBlob| D3D12_SHADER_BYTECODE {
                pShaderBytecode: b.GetBufferPointer(),
                BytecodeLength: b.GetBufferSize(),
            };
            let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                VS: code(&vs),
                PS: code(&ps),
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                ..Default::default()
            };
            desc.RTVFormats[0] = format;
            desc.BlendState.RenderTarget[0].RenderTargetWriteMask =
                D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
            let pso = device.CreateGraphicsPipelineState(&desc)?;
            Ok(Composer {
                root,
                pso,
                views: Vec::new(),
                step: device
                    .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
            })
        }
    }

    /// Each presenter command-list slot owns its own pair of SRVs. The swap
    /// chain may have several outstanding presents; the slot is selected by
    /// the completion fence, and its descriptors are only overwritten on reuse.
    pub(crate) fn record(
        &mut self,
        host: &Host,
        slot: usize,
        list: &ID3D12GraphicsCommandList,
        planes: [(&ID3D12Resource, DXGI_FORMAT); 2],
        back: &ID3D12Resource,
        (width, height): (u32, u32),
    ) -> windows::core::Result<()> {
        while self.views.len() <= slot {
            let heap = unsafe {
                host.device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                        NumDescriptors: 2,
                        Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        NodeMask: 0,
                    })?
            };
            self.views.push(heap);
        }
        let views = &self.views[slot];
        // SAFETY: an open list; the views are made in slots no frame in flight
        // reads; live textures.
        unsafe {
            let (cpu, gpu) = (
                views.GetCPUDescriptorHandleForHeapStart(),
                views.GetGPUDescriptorHandleForHeapStart(),
            );
            for (i, plane) in planes.iter().enumerate() {
                let at = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: cpu.ptr + (i * self.step as usize),
                };
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: plane.1,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV {
                            MipLevels: 1,
                            ..Default::default()
                        },
                    },
                };
                host.device
                    .CreateShaderResourceView(Some(plane.0), Some(&desc), at);
            }
            let rtv = host.rtv(Some(back), None);
            list.OMSetRenderTargets(1, Some(&rtv), false, None);
            list.SetDescriptorHeaps(&[Some(views.clone())]);
            list.SetGraphicsRootSignature(&self.root);
            list.SetPipelineState(&self.pso);
            let sharp = sharpen_constant();
            list.SetGraphicsRoot32BitConstants(0, 1, std::ptr::from_ref(&sharp).cast(), 0);
            list.SetGraphicsRootDescriptorTable(1, gpu);
            list.IASetPrimitiveTopology(
                windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            );
            list.RSSetViewports(&[D3D12_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            }]);
            list.RSSetScissorRects(&[windows::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            }]);
            list.DrawInstanced(3, 1, 0, 0);
        }
        Ok(())
    }
}

/// Select a legal float-sampled view of a display plane, preserving a typed
/// resource's format. Typeless resources use the corresponding display type.
pub(crate) fn view(d: &D3D12_RESOURCE_DESC) -> Option<DXGI_FORMAT> {
    if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D
        || d.DepthOrArraySize != 1
        || d.SampleDesc.Count != 1
        || d.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
    {
        return None;
    }
    match d.Format.0 {
        9 => Some(DXGI_FORMAT_R16G16B16A16_FLOAT),
        23 => Some(DXGI_FORMAT_R10G10B10A2_UNORM),
        27 => Some(DXGI_FORMAT_R8G8B8A8_UNORM),
        90 => Some(DXGI_FORMAT_B8G8R8A8_UNORM),
        10 | 11 | 13 | 24 | 26 | 28 | 29 | 31 | 67 | 87 | 91 => Some(d.Format),
        _ => None,
    }
}

/// Permissive display-plane SRV view for `@ui_plane_fallback`: accepts
/// additional display formats (`B8G8R8X8_*`) and resources carrying
/// `DENY_SHADER_RESOURCE` (signalling `needs_copy = true` so the fallback
/// copies subresource 0 into an SRV-capable scratch texture first).
pub(crate) fn view_fallback(d: &D3D12_RESOURCE_DESC) -> Option<(DXGI_FORMAT, bool)> {
    if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D || d.SampleDesc.Count != 1 {
        return None;
    }
    let fmt = match d.Format.0 {
        9 => DXGI_FORMAT_R16G16B16A16_FLOAT,
        23 => DXGI_FORMAT_R10G10B10A2_UNORM,
        27 => DXGI_FORMAT_R8G8B8A8_UNORM,
        90 => DXGI_FORMAT_B8G8R8A8_UNORM,
        92 => DXGI_FORMAT_B8G8R8X8_UNORM,
        10 | 11 | 13 | 24 | 26 | 28 | 29 | 31 | 67 | 87 | 88 | 91 | 93 => d.Format,
        _ => return None,
    };
    let needs_copy = d.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE);
    Some((fmt, needs_copy))
}

#[cfg(all(test, feature = "diagnostics"))]
mod tests {
    use super::*;

    #[test]
    fn composes_scaled_premultiplied_plane_on_gpu() {
        let Some(host) = crate::host::host() else {
            eprintln!("skipping display-plane readback: no D3D12 device");
            return;
        };
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let mut compositor = Composer::new(host, format).unwrap();
        let list = host.new_list().unwrap();
        let texture = |width: u64| -> ID3D12Resource {
            let mut resource = None;
            let desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: width,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                ..Default::default()
            };
            unsafe {
                host.device
                    .CreateCommittedResource(
                        &D3D12_HEAP_PROPERTIES {
                            Type: D3D12_HEAP_TYPE_DEFAULT,
                            ..Default::default()
                        },
                        D3D12_HEAP_FLAG_NONE,
                        &desc,
                        D3D12_RESOURCE_STATE_RENDER_TARGET,
                        None,
                        &mut resource,
                    )
                    .unwrap()
            };
            resource.unwrap()
        };
        // A half-red base at one resolution. The overlay at output resolution
        // contains transparent, half-opaque green and fully opaque blue pixels.
        let base = texture(1);
        let overlay = texture(3);
        let output = texture(3);
        let target = D3D12_RESOURCE_STATE_RENDER_TARGET;
        let read = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
        let cmds = &list.list;
        unsafe {
            cmds.ClearRenderTargetView(host.rtv(Some(&base), None), &[0.5, 0.0, 0.0, 1.0], None);
            let overlay_rtv = host.rtv(Some(&overlay), None);
            let colors = [
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.5, 0.0, 0.5],
                [0.0, 0.0, 1.0, 1.0],
            ];
            for (i, color) in colors.iter().enumerate() {
                let rect = windows::Win32::Foundation::RECT {
                    left: i as i32,
                    right: i as i32 + 1,
                    top: 0,
                    bottom: 1,
                };
                cmds.ClearRenderTargetView(overlay_rtv, color, Some(&[rect]));
            }
            cmds.ResourceBarrier(&[
                crate::host::transition(&base, target, read),
                crate::host::transition(&overlay, target, read),
            ]);
            compositor
                .record(
                    host,
                    0,
                    cmds,
                    [(&base, format), (&overlay, format)],
                    &output,
                    (3, 1),
                )
                .unwrap();
            cmds.ResourceBarrier(&[crate::host::transition(
                &output,
                target,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            let (buffer, footprint) =
                crate::capture::read_back(&host.device, cmds, &output).unwrap();
            list.close();
            host.execute(&[&list]);
            host.device.GetDeviceRemovedReason().unwrap();
            let mut mapped = std::ptr::null_mut();
            buffer.Map(0, None, Some(&mut mapped)).unwrap();
            let start = mapped.cast::<u8>().add(footprint.Offset as usize);
            let pixels: [u8; 12] = std::slice::from_raw_parts(start, 12).try_into().unwrap();
            buffer.Unmap(0, None);
            for (actual, expected) in pixels
                .iter()
                .zip([128, 0, 0, 255, 64, 128, 0, 255, 0, 0, 255, 255])
            {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "unexpected composite {pixels:?}"
                );
            }
            eprintln!("D3D12 display-plane readback RGBA: {pixels:?}");
        }
    }
}
