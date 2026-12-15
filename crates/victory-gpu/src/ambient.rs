//! A stand-in for the indirect light the title traces rays for.
//!
//! With the ray-tracing structure builder off (`crate::pipeline::builder_runs`)
//! the title's rays find nothing. Its program that resolves the diffuse light
//! of its screen probes (`CS_ScreenProbes_TemporalResolve_*`) then leaves the
//! sky's light outdoors, nothing indoors (walls are black where no lamp or
//! sun reaches) and, in blocks of the picture's tiles, what the probes'
//! memory held. Right after that program the light is raised to an estimate
//! and bounded by a multiple of it.
//!
//! That a stand-in can be put there, and in which of the program's images,
//! is upstream find (upstream, 06031237, 4f45ab88, cd9f78ce,
//! GPL-3.0-or-later), which puts a constant there, shaded in creases from the
//! scene's depth. The estimate here is worked out from the frame instead, so
//! it follows the hour, the room and its lamps by itself: the light the
//! visible surfaces send out (the title keeps it for its own screen traces:
//! `CS_CacheScreenSpaceRadiance`, the frame before) is averaged in 64x36
//! cells, and every point gets the mean of the cells weighted by the share of
//! its surroundings they cover, as a directional value (first-order harmonics
//! at 160x90 points, taken between them by depth).
//!
//! What it assumes: what is not on screen sends out what is (with a slow
//! mean of the last seconds, so that turning into a dark corner is not black
//! at once). No occlusion but the creases'.
//!
//! `VICTORY_AMBIENT`:
//! - unset or `0`/`off`: the title's own output.
//! - a number: that share of the estimate (1: all of it).
//! - `constant:<level>`: the constant, as upstream fork has it.
//!
//! `VICTORY_AMBIENT_SHADE=<strength>,<radius in metres>` sets the creases.
//!
//! The air of a room is lit by the same probes: without rays they hold the
//! sky's light indoors too, a brown veil at sunset. `VICTORY_AMBIENT_AIR`
//! bounds what the air scatters by a multiple of the light around.

use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};

/// Programs of the title the stand-in follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    /// Resolves the diffuse + rough-specular GI (`CS_ScreenProbes_TemporalResolve*`).
    Resolve { cb: bool },
    /// Keeps the light visible surfaces send out.
    Radiance,
    /// Adds the lamps' light to what the air scatters (the last program
    /// that writes that volume before it is summed up along the view).
    Air,
    /// Resolves smooth opaque reflections over time (`CS_TemporalResolve*_Opaque*`,
    /// dispatched via ExecuteIndirect).
    Reflect(ReflectKind),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReflectKind {
    Opaque2,
    Opaque1,
    OpaquePlain,
}

impl ReflectKind {
    pub(crate) const fn slots(self) -> [(u8, u32); 2] {
        match self {
            Self::Opaque2 => REFLECTED,
            Self::Opaque1 => REFLECTED_1,
            Self::OpaquePlain => REFLECTED_PLAIN,
        }
    }
}

/// The program's part in this, by its name in the container.
pub(crate) fn role(container: &[u8]) -> Option<Role> {
    let has = |name: &[u8]| container.windows(name.len()).any(|w| w == name);
    if has(b"CS_ScreenProbes_TemporalResolve_CB") {
        Some(Role::Resolve { cb: true })
    } else if has(b"CS_ScreenProbes_TemporalResolve") {
        Some(Role::Resolve { cb: false })
    } else if has(b"CS_CacheScreenSpaceRadiance") {
        Some(Role::Radiance)
    } else if has(b"CS_AccumulateLocalLightInscatteringVolume") {
        Some(Role::Air)
    } else if has(b"CS_TemporalResolve2_Opaque") {
        Some(Role::Reflect(ReflectKind::Opaque2))
    } else if has(b"CS_TemporalResolve1_Opaque") {
        Some(Role::Reflect(ReflectKind::Opaque1))
    } else if has(b"CS_TemporalResolveOpaque") {
        Some(Role::Reflect(ReflectKind::OpaquePlain))
    } else {
        None
    }
}

/// Where the resolve writes the diffuse light (R9G9B9E5 as 32-bit integers)
/// and reads the scene's depth, and where the other writes the light of
/// visible surfaces: root parameter and place in its table, in dwords.
pub(crate) const LIGHT: (u8, u32) = (1, 176);
pub(crate) const LIGHT_CB: (u8, u32) = (1, 184);
/// Rough-surface specular GI UAV (`R32_UINT` R9G9B9E5) written by `CS_ScreenProbes_TemporalResolve*`.
pub(crate) const ROUGH_SPEC: (u8, u32) = (1, 160);
pub(crate) const ROUGH_SPEC_CB: (u8, u32) = (1, 168);
/// Legacy stencil slot mistakenly used as depth before `@floor_gloss_fix`.
pub(crate) const DEPTH_LEGACY: (u8, u32) = (0, 464);
/// Real Scene Depth SRV (`R32_FLOAT`) in `CS_ScreenProbes_TemporalResolve*`.
pub(crate) const DEPTH: (u8, u32) = (0, 688);
/// Scene Stencil SRV (`X32_TYPELESS_G8X24_UINT`, bit 3 `0x08` = `IS_INTERIOR`).
pub(crate) const STENCIL: (u8, u32) = (0, 464);
/// Smooth opaque reflection resolve UAV slots (`R32_UINT` R9G9B9E5) and depth SRV (`R32_FLOAT`).
pub(crate) const REFLECTED: [(u8, u32); 2] = [(1, 128), (1, 144)];
pub(crate) const REFLECTED_1: [(u8, u32); 2] = [(1, 136), (1, 152)];
pub(crate) const REFLECTED_PLAIN: [(u8, u32); 2] = [(1, 120), (1, 136)];
pub(crate) const REFLECT_DEPTH: (u8, u32) = (0, 752);
pub(crate) const RADIANCE: (u8, u32) = (1, 16);
/// Where the light the air scatters is.
pub(crate) const AIR: (u8, u32) = (1, 32);

/// Live `@floor_gloss_fix=0|1` / `VICTORY_FLOOR_GLOSS_FIX` (default ON):
/// fixes indoor shiny/wet floors and glowing blue-white eyes under no-RT by
/// reading the real depth plane `(0, 688)`, caching Scene Stencil `(0, 464)`
/// bit 3 (`DEFERRED_MATERIAL_INTERIOR`), and bounding sky-poisoned indoor
/// rough-specular GI (`(1, 160)/(1, 168)`) and smooth opaque reflections
/// (`CS_TemporalResolve*_Opaque*`).
pub(crate) fn floor_gloss_fix_on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_FLOOR_GLOSS_FIX") {
        return on;
    }
    static ENV: OnceLock<bool> = OnceLock::new();
    let env_on = *ENV.get_or_init(|| crate::switch::env_override("VICTORY_FLOOR_GLOSS_FIX").unwrap_or(true));
    crate::switch::live_or(crate::switch::LiveFlag::FloorGlossFix, env_on)
}

/// Live `@ambient_safe=0|1` / `VICTORY_AMBIENT_SAFE` (default ON):
/// prevents black/brown screen collapse when looking down or away from the sun
/// via upward-only jump in `mean()`, default floor `0.04` (when
/// `VICTORY_AMBIENT_FLOOR` is unset), NaN/Inf guards, and floor-bounded `top`.
pub(crate) fn ambient_safe_on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_AMBIENT_SAFE") {
        return on;
    }
    static ENV: OnceLock<bool> = OnceLock::new();
    let env_on = *ENV.get_or_init(|| crate::switch::env_override("VICTORY_AMBIENT_SAFE").unwrap_or(true));
    crate::switch::live_or(crate::switch::LiveFlag::AmbientSafe, env_on)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Set {
    Off,
    Estimate(f32),
    Constant(f32),
}

fn parse(set: &str) -> Set {
    let set = set.trim();
    let number = |t: &str| t.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
    match set.strip_prefix("constant:") {
        Some(level) => number(level).map_or(Set::Off, Set::Constant),
        None => number(set).map_or(Set::Off, Set::Estimate),
    }
}

fn set() -> Set {
    static SET: OnceLock<Set> = OnceLock::new();
    let set = *SET.get_or_init(|| parse(&std::env::var("VICTORY_AMBIENT").unwrap_or_default()));
    match (set, live(&LIVE_LEVEL)) {
        // (Off at the start stays off: programs are looked for then.)
        (Set::Estimate(_), Some(level)) => Set::Estimate(level),
        _ => set,
    }
}

/// The level and the creases' strength given while the title runs (bits of a
/// number; NaN: none was), by the file of `VICTORY_SKIP_FILE`.
static LIVE_LEVEL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(f32::NAN.to_bits());
static LIVE_SHADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(f32::NAN.to_bits());

fn live(of: &std::sync::atomic::AtomicU32) -> Option<f32> {
    let v = f32::from_bits(of.load(std::sync::atomic::Ordering::Relaxed));
    v.is_finite().then_some(v)
}

/// The lines `@ambient=<level>` and `@shade=<strength>` of `text`; what it
/// does not name is as the variables have it.
pub(crate) fn read_live(text: &str) {
    let given = |name: &str| {
        let value = text.lines().find_map(|l| l.trim().strip_prefix('@')?.strip_prefix(name)?.strip_prefix('='))?;
        value.trim().parse::<f32>().ok().filter(|v| v.is_finite() && (0.0..=8.0).contains(v))
    };
    for (of, name) in [(&LIVE_LEVEL, "ambient"), (&LIVE_SHADE, "shade")] {
        of.store(given(name).unwrap_or(f32::NAN).to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the stand-in is on: set, and the title's rays find nothing.
pub(crate) fn on() -> bool {
    set() != Set::Off && !crate::pipeline::builder_runs()
}

/// The most the air scatters, as a multiple of the light around
/// (`VICTORY_AMBIENT_AIR=<multiple>`; unset or 0: what the title has).
fn air() -> f32 {
    static SET: OnceLock<f32> = OnceLock::new();
    *SET.get_or_init(|| {
        let set = std::env::var("VICTORY_AMBIENT_AIR").unwrap_or_default();
        set.trim().parse().ok().filter(|v: &f32| v.is_finite() && *v > 0.0).unwrap_or(0.0)
    })
}

/// The least light around in estimate mode (`VICTORY_AMBIENT_FLOOR=<level>`;
/// unset: `0.04` when `@ambient_safe=1` (default ON), `0.0` when `@ambient_safe=0`).
/// The estimate is taken from the screen, so looking at dark ground made the
/// shade black ("day turns to night"); the constant cured that but put an even
/// grey in every shade. With a floor the estimate keeps its colour and never
/// goes under the level, tinted by the slow mean's colour (the sky's blue
/// outdoors, the lamps' warmth inside).
fn floor(safe: bool) -> f32 {
    static EXPLICIT: OnceLock<Option<f32>> = OnceLock::new();
    let explicit = *EXPLICIT.get_or_init(|| {
        let set = std::env::var("VICTORY_AMBIENT_FLOOR").ok()?;
        let t = set.trim();
        if t.is_empty() {
            return None;
        }
        t.parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0)
    });
    explicit.unwrap_or(if safe { 0.04 } else { 0.0 })
}

/// How the slow mean of the light around follows the frames
/// (`VICTORY_AMBIENT_SETTLE=<time constant in ms>[,<jump factor>[,<fresh
/// seconds>]]`; unset: 250,3; 0: 0.04 of the way a frame, as before, which is 25
/// frames: 0.8 s at the console's 30 frames a second, 2-4 s at 7-13). Set,
/// it is the same share of the way a second whatever the frame rate, and a
/// change by more than the jump factor (default 3; 0: none) is taken at
/// once. Fresh seconds (default 0: none): for that long after such a jump
/// the light the title's own resolve left is bounded by the estimate, not
/// four times it, rising back to four times by the end.
#[derive(Clone, Copy)]
struct Settle {
    ms: f32,
    jump: f32,
    fresh: f32,
}

fn settle() -> Option<Settle> {
    static SET: OnceLock<Option<Settle>> = OnceLock::new();
    *SET.get_or_init(|| {
        // Default on (250 ms, jump factor 3: reports/LIGHT-POPIN.md); `0`
        // gives the old 0.04 of the way a frame.
        let set = std::env::var("VICTORY_AMBIENT_SETTLE").unwrap_or_else(|_| "250,3".to_owned());
        let mut parts = set.split(',').map(|p| p.trim().parse::<f32>().ok());
        let ms = parts.next().flatten().filter(|v| v.is_finite() && *v > 0.0)?;
        let jump = parts.next().flatten().filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(3.0);
        let fresh = parts.next().flatten().filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.0);
        tracing::info!(
            ms,
            jump,
            fresh,
            "the stand-in's mean of the light around settles by the clock (VICTORY_AMBIENT_SETTLE)"
        );
        Some(Settle { ms, jump, fresh })
    })
}

/// The share of the way the slow mean goes at this frame's keeping
/// ([`Role::Radiance`]; the other passes do not read it).
fn follow(role: Role) -> f32 {
    match settle() {
        Some(settle) if role == Role::Radiance => 1.0 - (-frame_ms(role) / settle.ms).exp(),
        _ => 0.04,
    }
}

/// Milliseconds since the last keeping ([`Role::Radiance`], once a frame);
/// the first, and after a pause of over a second, as a frame of 30. Other
/// roles: the last answer.
fn frame_ms(role: Role) -> f32 {
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
    static LAST: AtomicU64 = AtomicU64::new(0);
    static DT: AtomicU32 = AtomicU32::new(0x4204_0000); // 33.0
    if role != Role::Radiance {
        return f32::from_bits(DT.load(Relaxed));
    }
    // (Asked twice in a keeping: the words and the share.)
    static ASKED: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if ASKED.swap(now, Relaxed) == now {
        return f32::from_bits(DT.load(Relaxed));
    }
    let last = LAST.swap(now, Relaxed);
    let dt = match now.saturating_sub(last) {
        0 => 1.0,
        dt if last == 0 || dt > 1000 => 33.0,
        dt => dt as f32,
    };
    DT.store(dt.to_bits(), Relaxed);
    dt
}

/// Strength and radius of the creases' shade.
fn shade() -> [f32; 2] {
    static SET: OnceLock<[f32; 2]> = OnceLock::new();
    let [strength, radius] = *SET.get_or_init(|| {
        let mut shade = [1.0, 0.6];
        let set = std::env::var("VICTORY_AMBIENT_SHADE").unwrap_or_default();
        for (to, v) in shade.iter_mut().zip(set.split(',')) {
            if let Ok(v) = v.trim().parse() {
                *to = v;
            }
        }
        shade
    });
    [live(&LIVE_SHADE).unwrap_or(strength), radius]
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=16, b0), DescriptorTable(SRV(t0)), DescriptorTable(UAV(u0)), UAV(u1), UAV(u2), UAV(u3)"
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
cbuffer Set : register(b0) {
    float level; float constant; float strength; float radius;
    float near; float tan_y; uint width; uint height;
    float follow; float most; float air; uint probe;
    float jump; float fresh; float dt; float least;
};
Texture2D<float> depth : register(t0);
// Cells: the light they send out (then, at CELLS, the slow mean), from
// CELLS + 1 on where they are.
RWStructuredBuffer<float4> cells : register(u1);
// Three a point: red, green and blue, each a mean and a direction.
RWStructuredBuffer<float4> points : register(u2);
// For the light probe (`crate::lightprobe`): sampled pixels, and the sums of
// what the title's resolve left, what was found and what was written.
RWByteAddressBuffer stats : register(u3);
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
bool bad3(float3 v) { return any((asuint(v) & 0x7f800000u) == 0x7f800000u); }
bool bad4(float4 v) { return any((asuint(v) & 0x7f800000u) == 0x7f800000u); }

// The point seen at a texel, in metres from the eye (x right, y up, z away).
float3 seen(int2 p, float2 size) {
    uint dw, dh;
    depth.GetDimensions(dw, dh);
    int2 dp = clamp(int2((float2(p) + 0.5) * float2(dw, dh) / size), int2(0, 0), int2(dw, dh) - 1);
    float d = depth.Load(int3(dp, 0));
    float z = min(near / max(d, 1e-7), 1000.0);
    float2 ndc = (float2(p) + 0.5) / size * 2.0 - 1.0;
    return float3(ndc.x * tan_y * size.x / size.y * z, -ndc.y * tan_y * z, z);
}

#ifdef KEEP
RWTexture2D<float3> radiance : register(u0);
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void keep(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    radiance.GetDimensions(w, h);
    float3 sum = 0;
    for (uint y = 0; y < 5; y++) for (uint x = 0; x < 5; x++) {
        uint2 p = uint2((float2(at.xy) + (float2(x, y) + 0.5) / 5.0) * float2(w, h) / float2(CX, CY));
        float3 c = max(radiance[p], 0.0);
        c = any(isnan(c)) || any(isinf(c)) ? 0.0 : c;
        // Lamps and glints count, but not for everything.
        sum += c / max(1.0, dot(c, LUMA) / 20.0);
    }
    cells[at.y * CX + at.x] = float4(sum / 25.0, 1.0);
}
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void mean() {
    bool safe_mode = (probe & 2u) != 0u;
    float3 sum = 0;
    for (uint i = 0; i < CELLS; i++) sum += cells[i].rgb;
    float4 was = cells[CELLS];
    if (safe_mode && bad4(was)) was = 0.0;
    float3 now = sum / CELLS;
    if (safe_mode && bad3(now)) now = 0.0;
    // (`jump` > 0: with `@ambient_safe=1`, upward-only jump so stepping into
    // bright light snaps while looking down at dark ground decays smoothly;
    // with `@ambient_safe=0`, symmetric jump as before.)
    float a = max(dot(now, LUMA), 1e-5), b = max(dot(was.rgb, LUMA), 1e-5);
    bool jumped = jump > 0.0 && (safe_mode ? (a > b * jump) : (max(a / b, b / a) > jump));
    // Its fourth part: seconds since the light around last jumped (from
    // 0.001; 0: nothing kept yet).
    float age = was.a > 0.0 && !jumped ? was.a + dt : 0.001;
    cells[CELLS] = float4(was.a > 0.0 ? lerp(was.rgb, now, jumped ? 1.0 : follow) : now, age);
}
#endif

#ifdef PLACE
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void place(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(CX, CY)), size);
    // `@ambient_larpfall` (Larp-Fall v2.2): sky seen through a window at 1000 m
    // weighs 1e6 against a room's 9 and floods it with sky light.
    float area_w = ((probe & 4u) != 0u) ? ((p.z >= 200.0) ? 0.02 : min(p.z * p.z, 25.0)) : p.z * p.z;
    cells[CELLS + 1 + at.y * CX + at.x] = float4(p, area_w);
}
#endif

#ifdef GATHER
[RootSignature(RS)]
[numthreads(8, 2, 1)]
void gather(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(PX, PY)), size);
    float r2 = 0.25 + 0.0025 * p.z * p.z;
    float whole = 0;
    float3 toward = 0, light = 0, red = 0, green = 0, blue = 0;
    for (uint i = 0; i < CELLS; i++) {
        float4 c = cells[CELLS + 1 + i];
        float3 L = cells[i].rgb;
        float3 d = c.xyz - p;
        float dd = dot(d, d);
        float w = c.w / (dd + r2);
        float3 dir = d / sqrt(dd + 0.25 * r2);
        whole += w;
        toward += w * dir;
        light += w * L;
        red += w * L.r * dir;
        green += w * L.g * dir;
        blue += w * L.b * dir;
    }
    whole = max(whole, 1e-6);
    light /= whole;
    toward /= whole;
    uint at0 = (at.y * PX + at.x) * 3;
    points[at0] = float4(red / whole - light.r * toward, light.r);
    points[at0 + 1] = float4(green / whole - light.g * toward, light.g);
    points[at0 + 2] = float4(blue / whole - light.b * toward, light.b);
}
#endif

#ifdef GATHER_FAST
#define GATHER_TILE 64
groupshared float4 sh_pos[GATHER_TILE];
groupshared float3 sh_lit[GATHER_TILE];
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void gather_fast(uint3 at : SV_DispatchThreadID, uint gi : SV_GroupIndex) {
    float2 size = float2(width, height);
    bool valid = (at.x < PX && at.y < PY);
    uint2 safe_at = min(at.xy, uint2(PX - 1, PY - 1));
    float3 p = seen(int2((float2(safe_at) + 0.5) * size / float2(PX, PY)), size);
    float r2 = 0.25 + 0.0025 * p.z * p.z;
    float r2_q = 0.25 * r2;
    float whole = 0;
    float3 toward = 0, light = 0, red = 0, green = 0, blue = 0;
    for (uint base = 0; base < CELLS; base += GATHER_TILE) {
        sh_pos[gi] = cells[CELLS + 1 + base + gi];
        sh_lit[gi] = cells[base + gi].rgb;
        GroupMemoryBarrierWithGroupSync();
        for (uint k = 0; k < GATHER_TILE; k++) {
            float4 c = sh_pos[k];
            float3 L = sh_lit[k];
            float3 d = c.xyz - p;
            float dd = dot(d, d);
            float w = c.w * rcp(dd + r2);
            float3 wdir = d * (w * rsqrt(dd + r2_q));
            whole += w;
            toward += wdir;
            light += w * L;
            red += L.r * wdir;
            green += L.g * wdir;
            blue += L.b * wdir;
        }
        GroupMemoryBarrierWithGroupSync();
    }
    if (!valid) return;
    float inv_w = rcp(max(whole, 1e-6));
    light *= inv_w;
    toward *= inv_w;
    uint at0 = (at.y * PX + at.x) * 3;
    points[at0] = float4(red * inv_w - light.r * toward, light.r);
    points[at0 + 1] = float4(green * inv_w - light.g * toward, light.g);
    points[at0 + 2] = float4(blue * inv_w - light.b * toward, light.b);
}
#endif

#ifdef AIR
RWTexture3D<float3> scattered : register(u0);
// No more than a multiple of the light around: of the room as the last
// seconds showed it, and of the surface seen in this direction (towards a
// window the air outside may be as bright as the sky is).
[RootSignature(RS)]
[numthreads(8, 8, 2)]
void clear_air(uint3 at : SV_DispatchThreadID) {
    uint w, h, d;
    scattered.GetDimensions(w, h, d);
    if (at.x >= w || at.y >= h || at.z >= d) return;
    uint2 q = min(uint2((float2(at.xy) + 0.5) / float2(w, h) * float2(PX, PY)), uint2(PX - 1, PY - 1));
    uint at0 = (q.y * PX + q.x) * 3;
    float3 seen_there = float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
    float far = float(at.z) / float(d);
    float room = dot(cells[CELLS].rgb, LUMA), here = dot(seen_there, LUMA);
    // `@ambient_larpfall` (Larp-Fall v2.1): near air no brighter than the darker
    // of room and spot, so a sunny window does not fill a room with milky fog.
    float cap = air * (((probe & 4u) != 0u) ? lerp(min(room, here), here, far * far) : lerp(room, here, far));
    float3 c = scattered[at];
    if ((probe & 2u) != 0u && bad3(c)) {
        scattered[at] = 0.0;
        return;
    }
    float has = dot(c, LUMA);
    if (has > cap && has > 1e-6) scattered[at] = c * (cap / has);
}
#endif

#ifdef RAISE
RWTexture2D<uint> light : register(u0);
float3 unpack(uint v) {
    return float3(v & 511, (v >> 9) & 511, (v >> 18) & 511) * exp2(float(v >> 27) - 24.0);
}
uint pack(float3 c) {
    c = clamp(c, 0.0, 65408.0);
    float top = max(c.r, max(c.g, c.b));
    int e = clamp(int(floor(log2(max(top, 1e-9)))) + 16, 0, 31);
    float scale = exp2(float(24 - e));
    if (top * scale >= 511.5) { e = min(e + 1, 31); scale = exp2(float(24 - e)); }
    uint3 m = min(uint3(c * scale + 0.5), 511u);
    return m.r | (m.g << 9) | (m.b << 18) | (uint(e) << 27);
}
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void raise(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    if (at.x >= width || at.y >= height) return;
    int2 p = int2(at.xy);
    float3 c = seen(p, size);
    float3 l = seen(p + int2(-1, 0), size), r = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(r.z - c.z) ? c - l : r - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    // How open it is (as in upstream cd9f78ce).
    float open = 1.0;
    float px = min(radius * size.y / (2.0 * tan_y * c.z), 128.0);
    float noise = frac(52.9829189 * frac(dot(float2(p), float2(0.06711056, 0.00583715))));
    if (strength > 0.0 && px >= 1.5 && c.z < 400.0) {
        float sum = 0.0;
        const int N = 12;
        for (int i = 0; i < N; i++) {
            float a = i * 2.399963 + noise * 6.2831853;
            float2 o = float2(cos(a), sin(a)) * (sqrt((i + 0.5) / N) * px);
            float3 v = seen(p + int2(round(o)), size) - c;
            float vv = dot(v, v);
            float over = dot(v, n) - 0.004 * c.z - 0.005;
            float range_w = saturate(1.0 - vv / (radius * radius));
            // `@ambient_larpfall` (Larp-Fall v2.1): no darkening across a silhouette's
            // depth jump (speckled trails behind vehicles).
            if ((probe & 4u) != 0u) range_w *= saturate(1.0 - abs(v.z) / max(0.12 * c.z, 0.20));
            sum += max(over, 0.0) / sqrt(vv + 1e-6) * range_w;
        }
        open = saturate(1.0 - strength * 2.0 * sum / N);
    }
    float3 found;
    if (constant > 0.0) {
        found = float3(1.0, 0.98, 0.94) * constant * open;
        light[p] = pack(found);
        return;
    }
    // Between the four points around, those at its own depth first; which
    // four is dithered a little.
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5 + (noise - 0.5) * 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float4 sr = 0, sg = 0, sb = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float z = seen(int2((float2(q) + 0.5) * size / float2(PX, PY)), size).z;
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        float w = (b.x * b.y + 1e-3) / (0.02 + abs(z - c.z) / c.z);
        uint at0 = (q.y * PX + q.x) * 3;
        sr += w * points[at0];
        sg += w * points[at0 + 1];
        sb += w * points[at0 + 2];
        sum += w;
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    found = all + 1.2 * float3(dot(sr.xyz, n), dot(sg.xyz, n), dot(sb.xyz, n)) / sum;
    found = clamp(found, 0.2 * all, 2.5 * all);
    found = lerp(found, cells[CELLS].rgb, 0.2) * level * open;
    // (VICTORY_AMBIENT_FLOOR) Never under `least`, in the slow mean's colour
    // (its saturation held to a sane range).
    if (least > 0.0) {
        float3 mean = max(cells[CELLS].rgb, 0.0);
        float3 tint = mean / max(dot(mean, LUMA), 1e-4);
        tint = dot(mean, LUMA) > 1e-5 ? clamp(tint, 0.6, 1.6) : float3(1.0, 0.98, 0.94);
        found = max(found, tint * least * open);
    }
    bool safe_mode = (probe & 2u) != 0u;
    if (safe_mode && bad3(found)) found = float3(1.0, 0.98, 0.94) * least * open;
    float3 was = unpack(light[p]);
    if (safe_mode && bad3(was)) was = 0.0;
    // Filter magenta garbage probes left by uninitialized/corrupted memory on AMD.
    if (was.g < 0.5 * min(was.r, was.b) && max(was.r, was.b) > 0.02) was = 0.0;
    float left = dot(was, LUMA);
    // What the program left counts as far as it can be true: the sky's light
    // outdoors, not the blocks of other memory.
    // For `fresh` seconds after the light around jumped (a new room) the
    // title's leftover counts for no more than the estimate, then up to
    // `most` times it again: its history holds the place before.
    float bound = fresh > 0.0 ? lerp(1.0, most, saturate(cells[CELLS].a / fresh)) : most;
    float top = safe_mode
        ? max(max(dot(found, LUMA), least) * bound, 1e-6)
        : max(dot(found, LUMA) * bound, 1e-6);
    float has = dot(was, LUMA);
    was *= min(1.0, top / max(has, 1e-6));
    float3 written = max(was, found);
    if (safe_mode && bad3(written)) written = found;
    light[p] = pack(written);
    if ((probe & 1u) != 0u && (at.x & 15) == 0 && (at.y & 15) == 0) {
        uint ignored;
        stats.InterlockedAdd(0, 1, ignored);
        stats.InterlockedAdd(4, uint(min(left, 1000.0) * 256.0), ignored);
        stats.InterlockedAdd(8, uint(min(dot(found, LUMA), 1000.0) * 256.0), ignored);
        stats.InterlockedAdd(12, uint(min(dot(written, LUMA), 1000.0) * 256.0), ignored);
    }
}
#endif
"#;

/// Bytes of the cells' buffer, the points', and the 160x90 interior-mask cache.
const CELLS: u64 = 64 * 36;
const CELL_BYTES: u64 = (2 * CELLS + 1) * 16;
const POINT_BYTES: u64 = 160 * 90 * 48;
/// 160x90 float2(depth_z, interior_frac) + 1 header float2(ready_flag, 0).
const INTERIOR_BYTES: u64 = (160 * 90 + 1) * 8;
/// Where the slow mean is among the cells (float4s).
pub(crate) const CELLS_AT: u32 = CELLS as u32;

const SOURCE_GLOSS: &str = r#"
#define RS_GLOSS "RootConstants(num32BitConstants=16, b0), DescriptorTable(SRV(t0)), DescriptorTable(SRV(t1)), DescriptorTable(UAV(u0)), UAV(u1), UAV(u2), UAV(u3)"
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
#define INTERIOR_HDR (PX * PY)
cbuffer Set : register(b0) {
    float level; float constant; float strength; float radius;
    float near; float tan_y; uint width; uint height;
    float follow; float most; float air; uint flags;
    float jump; float fresh; float dt; float least;
};
Texture2D<float> depth : register(t0);
Texture2D<uint2> stencil_tex : register(t1);
RWTexture2D<uint> target : register(u0);
RWStructuredBuffer<float4> cells : register(u1);
RWStructuredBuffer<float4> points : register(u2);
RWStructuredBuffer<float2> interior_buf : register(u3);
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
bool bad3(float3 v) { return any((asuint(v) & 0x7f800000u) == 0x7f800000u); }
bool bad4(float4 v) { return any((asuint(v) & 0x7f800000u) == 0x7f800000u); }

float3 seen(int2 p, float2 size) {
    uint dw, dh;
    depth.GetDimensions(dw, dh);
    int2 dp = clamp(int2((float2(p) + 0.5) * float2(dw, dh) / size), int2(0, 0), int2(dw, dh) - 1);
    float d = depth.Load(int3(dp, 0));
    float z = min(near / max(d, 1e-7), 1000.0);
    float2 ndc = (float2(p) + 0.5) / size * 2.0 - 1.0;
    return float3(ndc.x * tan_y * size.x / size.y * z, -ndc.y * tan_y * z, z);
}

float3 unpack(uint v) {
    return float3(v & 511, (v >> 9) & 511, (v >> 18) & 511) * exp2(float(v >> 27) - 24.0);
}

uint pack(float3 c) {
    c = clamp(c, 0.0, 65408.0);
    float top = max(c.r, max(c.g, c.b));
    int e = clamp(int(floor(log2(max(top, 1e-9)))) + 16, 0, 31);
    float scale = exp2(float(24 - e));
    if (top * scale >= 511.5) { e = min(e + 1, 31); scale = exp2(float(24 - e)); }
    uint3 m = min(uint3(c * scale + 0.5), 511u);
    return m.r | (m.g << 9) | (m.b << 18) | (uint(e) << 27);
}

bool is_garbage(float3 c) {
    if (any(isnan(c)) || any(isinf(c))) return true;
    return (c.g < 0.5 * min(c.r, c.b) && max(c.r, c.b) > 0.02);
}

bool is_sky_tinted(float3 c) {
    float l = dot(c, LUMA);
    return l > 0.03 && c.b > 1.22 * max(c.r, c.g);
}

float cached_interior(float2 uv, float cz) {
    if (interior_buf[INTERIOR_HDR].x < 0.5) return 0.0;
    float2 g = uv * float2(PX, PY) - 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float acc = 0.0, wsum = 0.0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float2 cell = interior_buf[q.y * PX + q.x];
        float2 b = float2(k & 1 ? f.x : 1.0 - f.x, k >> 1 ? f.y : 1.0 - f.y);
        float w = (b.x * b.y + 1e-3) / (0.04 + abs(cell.x - cz) / max(cz, 0.1));
        acc += w * cell.y;
        wsum += w;
    }
    return acc / max(wsum, 1e-5);
}

float3 sample_dir_radiance(int2 p, float2 size, float3 c, float3 r) {
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float4 sr = 0, sg = 0, sb = 0;
    float sum = 0.0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float z = interior_buf[INTERIOR_HDR].x >= 0.5
            ? interior_buf[q.y * PX + q.x].x
            : seen(int2((float2(q) + 0.5) * size / float2(PX, PY)), size).z;
        float2 b = float2(k & 1 ? f.x : 1.0 - f.x, k >> 1 ? f.y : 1.0 - f.y);
        float w = (b.x * b.y + 1e-3) / (0.03 + abs(z - c.z) / max(c.z, 0.1));
        uint at0 = (uint(q.y) * PX + uint(q.x)) * 3u;
        sr += w * points[at0];
        sg += w * points[at0 + 1u];
        sb += w * points[at0 + 2u];
        sum += w;
    }
    float3 all = max(float3(sr.w, sg.w, sb.w) / max(sum, 1e-5), 0.0);
    float3 dir_rad = all + 1.5 * float3(dot(sr.xyz, r), dot(sg.xyz, r), dot(sb.xyz, r)) / max(sum, 1e-5);
    dir_rad = clamp(dir_rad, 0.15 * all, 3.0 * all);
    float3 mean = max(cells[CELLS].rgb, 0.0);
    return lerp(dir_rad, mean, 0.35) * max(level, 0.5);
}

#ifdef CACHE_INTERIOR
[RootSignature(RS_GLOSS)]
[numthreads(8, 8, 1)]
void cache_interior(uint3 at : SV_DispatchThreadID) {
    if (at.x >= PX || at.y >= PY) return;
    bool has_stencil = (flags & 1u) != 0u;
    if (at.x == 0u && at.y == 0u) {
        interior_buf[INTERIOR_HDR] = float2(has_stencil ? 1.0 : 0.0, 0.0);
    }
    float2 size = float2(width, height);
    float2 base = (float2(at.xy) + 0.5) * size / float2(PX, PY);
    float z = seen(int2(base), size).z;
    float hits = 0.0;
    if (has_stencil && z < 900.0) {
        uint sw, sh;
        stencil_tex.GetDimensions(sw, sh);
        float2 ssize = float2(sw, sh);
        int2 c0 = clamp(int2((float2(at.xy) + 0.5) * ssize / float2(PX, PY)), int2(0, 0), int2(ssize) - 1);
        int2 st_off = max(int2(1, 1), int2(ssize / float2(PX, PY) * 0.35));
        int2 offs[4] = { int2(0, 0), int2(st_off.x, 0), int2(0, st_off.y), int2(-st_off.x, -st_off.y) };
        for (int i = 0; i < 4; i++) {
            int2 q = clamp(c0 + offs[i], int2(0, 0), int2(ssize) - 1);
            if ((stencil_tex.Load(int3(q, 0)).g & 8u) != 0u) hits += 0.25;
        }
    }
    interior_buf[at.y * PX + at.x] = float2(z, hits);
}
#endif

#ifdef CLAMP_SPEC
// Bounds sky-poisoned specular/reflection radiance (rough_spec `(1,160)/(1,168)`
// or smooth reflections `CS_TemporalResolve*_Opaque*`) on indoor surfaces while
// leaving outdoor surfaces untouched.
[RootSignature(RS_GLOSS)]
[numthreads(8, 8, 1)]
void clamp_spec(uint3 at : SV_DispatchThreadID) {
    if (at.x >= width || at.y >= height) return;
    float2 size = float2(width, height);
    int2 p = int2(at.xy);
    float3 c = seen(p, size);
    if (c.z > 900.0) return;

    float3 raw = unpack(target[p]);
    bool bad = is_garbage(raw);
    float3 sp = bad ? float3(0.0, 0.0, 0.0) : raw;

    bool direct_stencil = (flags & 1u) != 0u;
    bool is_smooth_refl = (flags & 2u) != 0u;
    float2 uv = (float2(p) + 0.5) / size;
    float int_w;
    if (direct_stencil) {
        uint sw, sh;
        stencil_tex.GetDimensions(sw, sh);
        int2 sp_at = clamp(int2(uv * float2(sw, sh)), int2(0, 0), int2(sw, sh) - 1);
        int_w = lerp(((stencil_tex.Load(int3(sp_at, 0)).g & 8u) != 0u) ? 1.0 : 0.0, cached_interior(uv, c.z), 0.35);
    } else {
        int_w = cached_interior(uv, c.z);
    }

    if (int_w <= 0.20) {
        if (bad) target[p] = pack(sp);
        return;
    }

    float sp_l = dot(sp, LUMA);
    if (!bad && sp_l <= 1e-4) return;

    float3 l = seen(p + int2(-1, 0), size), rr = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(rr.z - c.z) ? c - l : rr - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    float3 r = reflect(normalize(c), n);

    float3 found = sample_dir_radiance(p, size, c, r);
    float fl = max(dot(found, LUMA), 1e-5);
    float mult = is_smooth_refl ? 2.0 : 1.7;
    float cap = max(mult * fl, 0.04);
    bool sky_blue = is_sky_tinted(sp);
    if (bad || sp_l > cap || (sky_blue && sp_l > fl * 1.15)) {
        float scale = min(cap / max(sp_l, 1e-6), 1.0);
        float3 clamped = sp * scale;
        float3 room_tint = found * (min(sp_l, cap) / fl);
        float tint_w = sky_blue ? 0.85 : smoothstep(0.6, 0.15, scale);
        float3 out_sp = lerp(clamped, room_tint, tint_w);
        float blend = smoothstep(0.20, 0.55, int_w);
        target[p] = pack(lerp(sp, out_sp, blend));
    }
}
#endif
"#;

struct Pass {
    root: ID3D12RootSignature,
    root_gloss: ID3D12RootSignature,
    keep: ID3D12PipelineState,
    mean: ID3D12PipelineState,
    place: ID3D12PipelineState,
    gather: ID3D12PipelineState,
    gather_fast: ID3D12PipelineState,
    raise: ID3D12PipelineState,
    air: ID3D12PipelineState,
    cache_interior: ID3D12PipelineState,
    clamp_spec: ID3D12PipelineState,
    cells: ID3D12Resource,
    points: ID3D12Resource,
    stats: ID3D12Resource,
    interior: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn make(device: &ID3D12Device, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Pass> {
    let mut root: Option<ID3D12RootSignature> = None;
    let mut pipeline = |part: &str, entry| -> windows::core::Result<ID3D12PipelineState> {
        let code = crate::host::compile(&format!("#define {part}\n{SOURCE}"), entry, s!("cs_5_1"))?;
        // SAFETY: the root signature is inside the shader; plain creations.
        unsafe {
            if root.is_none() {
                root = Some(device.CreateRootSignature(0, &code)?);
            }
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            device.CreateComputePipelineState(&desc)
        }
    };
    let keep = pipeline("KEEP", s!("keep"))?;
    let mean = pipeline("KEEP", s!("mean"))?;
    let place = pipeline("PLACE", s!("place"))?;
    let gather = pipeline("GATHER", s!("gather"))?;
    let gather_fast = pipeline("GATHER_FAST", s!("gather_fast"))?;
    let raise = pipeline("RAISE", s!("raise"))?;
    let air = pipeline("AIR", s!("clear_air"))?;
    let mut root_gloss: Option<ID3D12RootSignature> = None;
    let mut pipeline_gloss = |part: &str, entry| -> windows::core::Result<ID3D12PipelineState> {
        let code = crate::host::compile(&format!("#define {part}\n{SOURCE_GLOSS}"), entry, s!("cs_5_1"))?;
        // SAFETY: root signature is embedded in the shader bytecode.
        unsafe {
            if root_gloss.is_none() {
                root_gloss = Some(device.CreateRootSignature(0, &code)?);
            }
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root_gloss),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            device.CreateComputePipelineState(&desc)
        }
    };
    let cache_interior = pipeline_gloss("CACHE_INTERIOR", s!("cache_interior"))?;
    let clamp_spec = pipeline_gloss("CLAMP_SPEC", s!("clamp_spec"))?;
    let made = |bytes| buffer(bytes).ok_or_else(windows::core::Error::empty);
    Ok(Pass {
        root: root.ok_or_else(windows::core::Error::empty)?,
        root_gloss: root_gloss.ok_or_else(windows::core::Error::empty)?,
        keep,
        mean,
        place,
        gather,
        gather_fast,
        raise,
        air,
        cache_interior,
        clamp_spec,
        cells: made(CELL_BYTES)?,
        points: made(POINT_BYTES)?,
        stats: made(256)?,
        interior: made(INTERIOR_BYTES)?,
    })
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = host()?;
        make(&host.device, |bytes| host.uav_buffer(bytes))
            .inspect_err(|e| tracing::warn!(error = %e, "no stand-in for the indirect light"))
            .ok()
    })
    .as_ref()
}

/// The probe's sums and the cells (with the slow mean), once the passes are
/// made and the stand-in is on.
pub(crate) fn probe_buffers() -> Option<(ID3D12Resource, ID3D12Resource)> {
    if !on() {
        return None;
    }
    pass().map(|p| (p.stats.clone(), p.cells.clone()))
}

/// Live `@ambient_fast=0|1` / `VICTORY_AMBIENT_FAST=1` (default OFF):
/// selects Wave64 `[numthreads(8,8,1)]` + `groupshared` LDS tiled `gather_fast`
/// and targeted buffer UAV barriers inside [`after`].
pub(crate) fn ambient_fast_on() -> bool {
    #[cfg(feature = "diagnostics")]
    if let Some(on) = crate::ab::pick("VICTORY_AMBIENT_FAST") {
        return on;
    }
    static ENV: OnceLock<bool> = OnceLock::new();
    let env_on = *ENV.get_or_init(|| crate::switch::on("VICTORY_AMBIENT_FAST"));
    crate::switch::live_or(crate::switch::LiveFlag::AmbientFast, env_on)
}

fn uav_barrier(list: &ID3D12GraphicsCommandList) {
    let barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: an open list; the barrier names no resource.
    unsafe { list.ResourceBarrier(&[barrier]) };
}

fn uav_barrier_for(list: &ID3D12GraphicsCommandList, res: &ID3D12Resource) {
    // SAFETY: borrowed COM pointer kept alive by caller (`list.keep(res)`).
    let barrier = D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                pResource: unsafe { std::mem::transmute_copy(res) },
            }),
        },
    };
    // SAFETY: open list with live UAV buffer `res`.
    unsafe { list.ResourceBarrier(&[barrier]) };
}

/// Whether the light of a frame has been kept: the estimate has something
/// to begin with.
static KEPT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the 160x90 interior-stencil cache has been populated at least once.
static INTERIOR_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What the passes read and write, as views in the heap the list has set.
pub(crate) struct Views {
    /// The image the title's program just wrote.
    pub(crate) image: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// The scene's depth, for [`Role::Resolve`] and [`Role::Reflect`].
    pub(crate) depth: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// Scene stencil SRV (`(0, 464)`, bit 3 = `IS_INTERIOR`), for [`Role::Resolve`].
    pub(crate) stencil: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    /// Rough-specular GI UAV (`(1, 160)/(1, 168)`), for [`Role::Resolve`].
    pub(crate) rough_spec: Option<D3D12_GPU_DESCRIPTOR_HANDLE>,
    /// The size of the image, and how many slices it has.
    pub(crate) size: [u32; 2],
    pub(crate) slices: u32,
}

/// After the title's program of that role, in `list` with the program's view
/// heap set. Replaces the list's compute root signature and pipeline; false
/// if it recorded nothing.
pub(crate) fn after(list: &HostList, role: Role, views: &Views) -> bool {
    use std::sync::atomic::Ordering;
    let Some(pass) = pass() else {
        return false;
    };
    let (level, constant) = match set() {
        Set::Off => return false,
        Set::Estimate(level) => (level, 0.0f32),
        Set::Constant(level) => (0.0, level),
    };
    let gloss_fix = floor_gloss_fix_on();
    if matches!(role, Role::Reflect(_)) && (!gloss_fix || constant > 0.0 || !INTERIOR_READY.load(Ordering::Relaxed)) {
        return false;
    }
    if role != Role::Radiance && constant == 0.0 && !KEPT.load(Ordering::Relaxed) {
        return false;
    }
    if role == Role::Air && (constant > 0.0 || air() == 0.0) {
        return false;
    }
    static SAID: Mutex<u32> = Mutex::new(0);
    {
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if *said < 6 {
            *said += 1;
            tracing::info!(?role, size = ?views.size, level, constant, gloss_fix, "a stand-in for the indirect light");
        }
    }
    list.keep(&pass.cells);
    list.keep(&pass.points);
    list.keep(&pass.stats);
    list.keep(&pass.interior);
    let [strength, radius] = shade();
    let floats = [level, constant, strength, radius, 0.1, 0.45];
    let mut words = [0u32; 16];
    for (to, v) in words.iter_mut().zip(floats) {
        *to = v.to_bits();
    }
    let safe = ambient_safe_on();
    words[15] = floor(safe).to_bits();
    words[6] = views.size[0];
    words[7] = views.size[1];
    words[8] = follow(role).to_bits();
    words[9] = 4.0f32.to_bits();
    words[10] = air().to_bits();
    words[11] = u32::from(crate::lightprobe::on())
        | (u32::from(safe) << 1)
        | (u32::from(crate::live_off!(crate::switch::LiveFlag::AmbientLarpFall, "VICTORY_AMBIENT_LARPFALL")) << 2);
    words[12] = settle().map_or(0.0, |s| s.jump).to_bits();
    words[13] = settle().map_or(0.0, |s| s.fresh).to_bits();
    words[14] = (frame_ms(role) / 1000.0).to_bits();
    let l = &list.list;
    let fast = ambient_fast_on();
    #[cfg(feature = "diagnostics")]
    list.note_timing(|| format!("ambient_standin {role:?}"));
    // SAFETY: an open list with the heap of the views set; the title's
    // program has just used both views, so their textures are in the states
    // these views need; buffers the list keeps.
    unsafe {
        if matches!(role, Role::Reflect(_)) {
            let mut gwords = words;
            gwords[11] = 2u32; // is_smooth_refl=1, direct_stencil=0 (uses cached interior_buf)
            uav_barrier(l);
            l.SetComputeRootSignature(&pass.root_gloss);
            l.SetComputeRoot32BitConstants(0, 16, gwords.as_ptr().cast(), 0);
            l.SetComputeRootDescriptorTable(1, views.depth);
            l.SetComputeRootDescriptorTable(2, views.depth);
            l.SetComputeRootDescriptorTable(3, views.image);
            l.SetComputeRootUnorderedAccessView(4, pass.cells.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(5, pass.points.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(6, pass.interior.GetGPUVirtualAddress());
            l.SetPipelineState(&pass.clamp_spec);
            l.Dispatch(views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
            uav_barrier(l);
            return true;
        }
        if gloss_fix && matches!(role, Role::Resolve { .. }) {
            let mut gwords = words;
            gwords[11] = u32::from(views.stencil.is_some());
            l.SetComputeRootSignature(&pass.root_gloss);
            l.SetComputeRoot32BitConstants(0, 16, gwords.as_ptr().cast(), 0);
            l.SetComputeRootDescriptorTable(1, views.depth);
            l.SetComputeRootDescriptorTable(2, views.stencil.unwrap_or(views.depth));
            l.SetComputeRootDescriptorTable(3, views.image);
            l.SetComputeRootUnorderedAccessView(4, pass.cells.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(5, pass.points.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(6, pass.interior.GetGPUVirtualAddress());
            l.SetPipelineState(&pass.cache_interior);
            l.Dispatch(20, 12, 1);
            uav_barrier_for(l, &pass.interior);
            INTERIOR_READY.store(true, Ordering::Relaxed);
        }
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 16, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, views.depth);
        l.SetComputeRootDescriptorTable(2, views.image);
        l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(5, pass.stats.GetGPUVirtualAddress());
        if fast {
            match role {
                Role::Radiance => {
                    uav_barrier(l);
                    l.SetPipelineState(&pass.keep);
                    l.Dispatch(8, 9, 1);
                    uav_barrier_for(l, &pass.cells);
                    l.SetPipelineState(&pass.mean);
                    l.Dispatch(1, 1, 1);
                    KEPT.store(true, Ordering::Relaxed);
                }
                Role::Air => {
                    uav_barrier(l);
                    l.SetPipelineState(&pass.air);
                    l.Dispatch(views.size[0].div_ceil(8), views.size[1].div_ceil(8), views.slices.div_ceil(2));
                    uav_barrier(l);
                }
                Role::Resolve { .. } => {
                    if constant == 0.0 {
                        // `place` and `gather_fast` only read depth SRV + internal `cells`
                        // and write internal `cells`/`points`, so they can overlap with the
                        // title's `34fb51b8` dispatch before one sync prior to `raise`.
                        l.SetPipelineState(&pass.place);
                        l.Dispatch(8, 9, 1);
                        uav_barrier_for(l, &pass.cells);
                        l.SetPipelineState(&pass.gather_fast);
                        l.Dispatch(20, 12, 1);
                    }
                    uav_barrier(l);
                    l.SetPipelineState(&pass.raise);
                    l.Dispatch(views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
                    uav_barrier(l);
                }
                Role::Reflect(_) => unreachable!(),
            }
        } else {
            uav_barrier(l);
            let run = |pso: &ID3D12PipelineState, x, y, z| {
                l.SetPipelineState(pso);
                l.Dispatch(x, y, z);
                uav_barrier(l);
            };
            match role {
                Role::Radiance => {
                    run(&pass.keep, 8, 9, 1);
                    run(&pass.mean, 1, 1, 1);
                    KEPT.store(true, Ordering::Relaxed);
                }
                Role::Air => run(&pass.air, views.size[0].div_ceil(8), views.size[1].div_ceil(8), views.slices.div_ceil(2)),
                Role::Resolve { .. } => {
                    if constant == 0.0 {
                        run(&pass.place, 8, 9, 1);
                        run(&pass.gather, 20, 45, 1);
                    }
                    run(&pass.raise, views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
                }
                Role::Reflect(_) => unreachable!(),
            }
        }
        if gloss_fix
            && constant == 0.0
            && matches!(role, Role::Resolve { .. })
            && let Some(rough_spec) = views.rough_spec
        {
            let mut gwords = words;
            gwords[11] = u32::from(views.stencil.is_some()); // direct_stencil, is_smooth_refl=0
            l.SetComputeRootSignature(&pass.root_gloss);
            l.SetComputeRoot32BitConstants(0, 16, gwords.as_ptr().cast(), 0);
            l.SetComputeRootDescriptorTable(1, views.depth);
            l.SetComputeRootDescriptorTable(2, views.stencil.unwrap_or(views.depth));
            l.SetComputeRootDescriptorTable(3, rough_spec);
            l.SetComputeRootUnorderedAccessView(4, pass.cells.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(5, pass.points.GetGPUVirtualAddress());
            l.SetComputeRootUnorderedAccessView(6, pass.interior.GetGPUVirtualAddress());
            l.SetPipelineState(&pass.clamp_spec);
            l.Dispatch(views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
            uav_barrier(l);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings() {
        assert_eq!(parse(""), Set::Off);
        assert_eq!(parse("off"), Set::Off);
        assert_eq!(parse("0"), Set::Off);
        assert_eq!(parse("0.8"), Set::Estimate(0.8));
        assert_eq!(parse("constant:0.3"), Set::Constant(0.3));
        assert_eq!(parse("constant:nan"), Set::Off);
    }

    #[test]
    fn roles_by_name() {
        assert_eq!(role(b"..CS_ScreenProbes_TemporalResolve_a911b49c_Wrapped.."), Some(Role::Resolve { cb: false }));
        assert_eq!(role(b"..CS_ScreenProbes_TemporalResolve_CB_a911b49c_Wrapped.."), Some(Role::Resolve { cb: true }));
        assert_eq!(role(b"..CS_CacheScreenSpaceRadiance_eed2fc35.."), Some(Role::Radiance));
        assert_eq!(role(b"CS_AccumulateLocalLightInscatteringVolume_7e2f5eef"), Some(Role::Air));
        assert_eq!(
            role(b"CS_TemporalResolve2_Opaque_FrameStatistics_f60c8f41"),
            Some(Role::Reflect(ReflectKind::Opaque2))
        );
        assert_eq!(role(b"CS_TemporalResolve"), None);
    }

    /// The passes compile with the system's compiler and the host takes them.
    #[test]
    fn the_passes_build() {
        let Some(host) = host() else {
            return;
        };
        make(&host.device, |bytes| host.uav_buffer(bytes)).expect("the passes");
    }

    /// Runs both `gather` (baseline 16-thread) and `gather_fast` (Wave64 + LDS)
    /// on the real hardware adapter with D3D12 Debug Layer enabled, verifying
    /// numerical equivalence (< 1e-4 max diff across all 160x90x12 floats) and
    /// measuring hardware GPU speedup via timestamp queries.
    #[test]
    fn gather_fast_matches_baseline_on_hardware_gpu() {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R32_FLOAT, DXGI_SAMPLE_DESC};
        use windows::Win32::Graphics::Dxgi::*;
        use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
        use windows::core::Interface;

        let _turn = crate::indirect::tests::warp_turn();
        // SAFETY: self-contained hardware GPU test with D3D12 Debug Layer.
        unsafe {
            let mut dbg: Option<ID3D12Debug> = None;
            let _ = D3D12GetDebugInterface(&mut dbg);
            if let Some(d) = dbg {
                d.EnableDebugLayer();
            }
            let Ok(factory) = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)) else {
                return;
            };
            let Ok(adapter) = factory.EnumAdapters(0) else {
                return;
            };
            let mut device: Option<ID3D12Device> = None;
            if D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
                return;
            }
            let Some(device) = device else { return };
            let info_queue: Option<ID3D12InfoQueue> = device.cast().ok();
            if let Some(iq) = &info_queue {
                iq.ClearStoredMessages();
            }
            let make_buf = |bytes: u64, heap_ty: D3D12_HEAP_TYPE, state: D3D12_RESOURCE_STATES, flags: D3D12_RESOURCE_FLAGS| -> Option<ID3D12Resource> {
                let heap = D3D12_HEAP_PROPERTIES { Type: heap_ty, ..Default::default() };
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: bytes,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                };
                let mut r = None;
                device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut r).ok()?;
                r
            };
            let pass = make(&device, |bytes| {
                make_buf(bytes, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
            })
            .expect("ambient pass compiles");

            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                    ..Default::default()
                })
                .expect("queue");
            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).expect("alloc");
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, None).expect("list");

            // Create a 640x360 R32_FLOAT depth texture + SRV/UAV descriptor heap.
            let tex_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
            let depth_desc = D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: 640,
                Height: 360,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_R32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
                ..Default::default()
            };
            let mut depth_tex: Option<ID3D12Resource> = None;
            device
                .CreateCommittedResource(&tex_heap, D3D12_HEAP_FLAG_NONE, &depth_desc, D3D12_RESOURCE_STATE_COMMON, None, &mut depth_tex)
                .expect("depth tex");
            let depth_tex = depth_tex.unwrap();

            let srv_heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    NumDescriptors: 2,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .expect("srv heap");
            let inc = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            let cpu0 = srv_heap.GetCPUDescriptorHandleForHeapStart();
            let srv_desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_R32_FLOAT,
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
                },
            };
            device.CreateShaderResourceView(&depth_tex, Some(&srv_desc), cpu0);
            let dummy_uav_buf = make_buf(256, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS).unwrap();
            let uav_desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: DXGI_FORMAT_R32_FLOAT,
                ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                    Buffer: D3D12_BUFFER_UAV { NumElements: 64, ..Default::default() },
                },
            };
            device.CreateUnorderedAccessView(
                &dummy_uav_buf,
                None,
                Some(&uav_desc),
                D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu0.ptr + inc },
            );

            // Populate deterministic non-trivial cell radiance & 3D positions in an UPLOAD buffer.
            let cells_up = make_buf(CELL_BYTES, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ, D3D12_RESOURCE_FLAG_NONE).unwrap();
            let mut ptr = std::ptr::null_mut();
            cells_up.Map(0, None, Some(&mut ptr)).expect("map cells_up");
            let f4 = std::slice::from_raw_parts_mut(ptr.cast::<[f32; 4]>(), (2 * CELLS + 1) as usize);
            for i in 0..CELLS as usize {
                let x = (i % 64) as f32 / 64.0;
                let y = (i / 64) as f32 / 36.0;
                f4[i] = [0.2 + 0.8 * x, 0.3 + 0.5 * y, 0.1 + 0.9 * (1.0 - x), 1.0];
                let z = 2.0 + 18.0 * ((i * 37 % 101) as f32 / 100.0);
                f4[CELLS as usize + 1 + i] = [(x - 0.5) * 10.0, (y - 0.5) * 6.0, z, z * z];
            }
            cells_up.Unmap(0, None);

            let out_base = make_buf(POINT_BYTES, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS).unwrap();
            let out_fast = make_buf(POINT_BYTES, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS).unwrap();
            let rb_base = make_buf(POINT_BYTES, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_FLAG_NONE).unwrap();
            let rb_fast = make_buf(POINT_BYTES, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_FLAG_NONE).unwrap();

            let mut qheap: Option<ID3D12QueryHeap> = None;
            device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 4, NodeMask: 0 },
                &mut qheap,
            ).expect("qheap");
            let qheap = qheap.unwrap();
            let qrb = make_buf(32, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_FLAG_NONE).unwrap();

            let mut words = [0u32; 16];
            words[4] = 0.1f32.to_bits();
            words[5] = 0.45f32.to_bits();
            words[6] = 640;
            words[7] = 360;

            list.CopyBufferRegion(&pass.cells, 0, &cells_up, 0, CELL_BYTES);
            list.ResourceBarrier(&[crate::host::transition(
                &pass.cells,
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
            )]);
            list.SetDescriptorHeaps(&[Some(srv_heap.clone())]);
            let gpu0 = srv_heap.GetGPUDescriptorHandleForHeapStart();
            list.SetComputeRootSignature(&pass.root);
            list.SetComputeRoot32BitConstants(0, 16, words.as_ptr().cast(), 0);
            list.SetComputeRootDescriptorTable(1, gpu0);
            list.SetComputeRootDescriptorTable(2, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: gpu0.ptr + inc as u64 });
            list.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
            list.SetComputeRootUnorderedAccessView(5, pass.stats.GetGPUVirtualAddress());

            // Run baseline gather (warm up GPU clock first, then measure cleanly)
            list.SetComputeRootUnorderedAccessView(4, out_base.GetGPUVirtualAddress());
            list.SetPipelineState(&pass.gather);
            list.Dispatch(20, 45, 1);
            uav_barrier(&list);
            list.EndQuery(&qheap, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            list.Dispatch(20, 45, 1);
            uav_barrier(&list);
            list.EndQuery(&qheap, D3D12_QUERY_TYPE_TIMESTAMP, 1);

            // Run Wave64 + LDS gather_fast
            list.SetComputeRootUnorderedAccessView(4, out_fast.GetGPUVirtualAddress());
            list.SetPipelineState(&pass.gather_fast);
            list.EndQuery(&qheap, D3D12_QUERY_TYPE_TIMESTAMP, 2);
            list.Dispatch(20, 12, 1);
            uav_barrier(&list);
            list.EndQuery(&qheap, D3D12_QUERY_TYPE_TIMESTAMP, 3);

            list.ResourceBarrier(&[
                crate::host::transition(&out_base, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE),
                crate::host::transition(&out_fast, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE),
            ]);
            list.CopyBufferRegion(&rb_base, 0, &out_base, 0, POINT_BYTES);
            list.CopyBufferRegion(&rb_fast, 0, &out_fast, 0, POINT_BYTES);
            list.ResolveQueryData(&qheap, D3D12_QUERY_TYPE_TIMESTAMP, 0, 4, &qrb, 0);
            list.Close().expect("close");

            let cl: ID3D12CommandList = list.cast().unwrap();
            queue.ExecuteCommandLists(&[Some(cl)]);
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).expect("fence");
            let ev = CreateEventW(None, false, false, None).expect("ev");
            queue.Signal(&fence, 1).expect("signal");
            fence.SetEventOnCompletion(1, ev).expect("wait");
            WaitForSingleObject(ev, INFINITE);

            let freq = queue.GetTimestampFrequency().unwrap_or(1) as f64;
            let mut qptr = std::ptr::null_mut();
            qrb.Map(0, None, Some(&mut qptr)).expect("map qrb");
            let ts = std::slice::from_raw_parts(qptr.cast::<u64>(), 4);
            let base_ms = ts[1].saturating_sub(ts[0]) as f64 * 1e3 / freq;
            let fast_ms = ts[3].saturating_sub(ts[2]) as f64 * 1e3 / freq;
            qrb.Unmap(0, None);

            let mut p0 = std::ptr::null_mut();
            let mut p1 = std::ptr::null_mut();
            rb_base.Map(0, None, Some(&mut p0)).expect("map rb_base");
            rb_fast.Map(0, None, Some(&mut p1)).expect("map rb_fast");
            let n = (POINT_BYTES / 4) as usize;
            let a = std::slice::from_raw_parts(p0.cast::<f32>(), n);
            let b = std::slice::from_raw_parts(p1.cast::<f32>(), n);
            let mut max_diff = 0.0f32;
            let mut non_zero = 0usize;
            for i in 0..n {
                assert!(a[i].is_finite() && b[i].is_finite(), "non-finite at {i}");
                if a[i].abs() > 1e-6 {
                    non_zero += 1;
                }
                max_diff = max_diff.max((a[i] - b[i]).abs());
            }
            rb_base.Unmap(0, None);
            rb_fast.Unmap(0, None);
            eprintln!("RX 580 ambient gather benchmark: baseline={base_ms:.3} ms, gather_fast(Wave64+LDS)={fast_ms:.3} ms, speedup={:.2}x, max_diff={max_diff:.2e}, non_zero={non_zero}/{n}", base_ms / fast_ms.max(1e-6));
            assert!(non_zero > n / 2, "expected non-trivial output");
            assert!(max_diff < 1e-4, "gather_fast diverged from baseline: max_diff={max_diff}");

            if let Some(iq) = &info_queue {
                let mut errors = 0u64;
                for i in 0..iq.GetNumStoredMessages() {
                    let mut len = 0usize;
                    let _ = iq.GetMessage(i, None, &mut len);
                    if len > 0 {
                        let mut mem = vec![0u8; len];
                        let msg = mem.as_mut_ptr().cast::<D3D12_MESSAGE>();
                        if iq.GetMessage(i, Some(msg), &mut len).is_ok() {
                            let sev = (*msg).Severity;
                            if sev == D3D12_MESSAGE_SEVERITY_ERROR || sev == D3D12_MESSAGE_SEVERITY_CORRUPTION {
                                errors += 1;
                            }
                        }
                    }
                }
                assert_eq!(errors, 0, "D3D12 Debug Layer reported errors in ambient gather_fast test");
            }
        }
    }
}
