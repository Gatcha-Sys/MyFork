//! Mouse and keyboard controls backed by `bindings.ini`.
//!
//! Ported from trustno1-coder/VIctory-NVIDIA (GPL-3.0-or-later):
//! - ItsMK1/VIctory-MnK-patches (`4715a428`): `bindings.ini` parser and mouse velocity look
//! - PR #1949 (`9727c6cf`, `5b932b2d`, `64e5b7d8`): pump-thread mouse button latching so LT+RT hold together
//! - `b4d79b3f` (Jesper-Andersson): bindable `WheelUp` / `WheelDown` pseudo-keys
//! - `f71c8b92` (adwen-007): pause cursor recenter while dragging/resizing the window
//! - `d59447b2` (hussainmussa): atomic `create_new` default `bindings.ini` safeguard
//! - `65155886` (Vladislav) / `ba69a9b6` (trustno1-coder): `prompt_keys` and `bound_buttons`

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use victory_core::pad::PadControl;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging as wm},
};

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};

/// The default RDR2-style mouse and keyboard bindings, written on first use if no file exists.
pub(crate) const DEFAULT_BINDINGS: &str = include_str!("../../../../bindings.ini");

/// Whether `vk` names a mouse button (`Mouse1`..=`Mouse5` are Windows virtual-key codes 1, 2, 4, 5, 6).
fn is_mouse_button(vk: u8) -> bool {
    matches!(vk, 1..=6)
}

/// Mouse buttons seen down by the window's message loop, one bit per virtual key:
/// `WM_*BUTTONDOWN` sets a bit, `WM_*BUTTONUP` clears it. Written on the title's window
/// thread and read by the 8 ms poll worker, so a press cannot be missed and LT+RT can be
/// held together reliably.
static LATCHED: AtomicU32 = AtomicU32::new(0);

/// True while mouse look has centered/captured the cursor inside the game window.
static CAPTURED: AtomicBool = AtomicBool::new(false);

#[allow(dead_code)]
pub(crate) fn is_captured() -> bool {
    CAPTURED.load(Relaxed)
}

pub(crate) fn latched_button(vk: u8) -> bool {
    latched(vk)
}

fn latched(vk: u8) -> bool {
    LATCHED.load(Relaxed) & (1 << vk) != 0
}

/// Forgets every latched mouse button (focus lost or window destroyed, so no `WM_*BUTTONUP` is coming).
pub(crate) fn forget_buttons() {
    LATCHED.store(0, Relaxed);
    CAPTURED.store(false, Relaxed);
}

/// Records a mouse button message from the window procedure for [`latched`].
/// Returns `true` if `message` was a mouse button press or release.
pub(crate) fn note_button(message: u32, wparam: usize) -> bool {
    let (vk, held) = match message {
        wm::WM_LBUTTONDOWN => (1u8, true),
        wm::WM_LBUTTONUP => (1u8, false),
        wm::WM_RBUTTONDOWN => (2, true),
        wm::WM_RBUTTONUP => (2, false),
        wm::WM_MBUTTONDOWN => (4, true),
        wm::WM_MBUTTONUP => (4, false),
        // `wparam` high word: XBUTTON1 is Mouse4, XBUTTON2 is Mouse5.
        wm::WM_XBUTTONDOWN | wm::WM_XBUTTONUP => {
            let which = ((wparam >> 16) & 0xffff) as u16;
            (if which == 2 { 6 } else { 5 }, message == wm::WM_XBUTTONDOWN)
        }
        _ => return false,
    };
    if held {
        LATCHED.fetch_or(1 << vk, Relaxed);
    } else {
        LATCHED.fetch_and(!(1 << vk), Relaxed);
    }
    true
}

const BUTTONS: &[(&str, u32)] = &[
    ("A", A),
    ("B", B),
    ("X", X),
    ("Y", Y),
    ("LB", LEFT_SHOULDER),
    ("RB", RIGHT_SHOULDER),
    ("LS", LEFT_STICK),
    ("RS", RIGHT_STICK),
    ("Menu", MENU),
    ("View", VIEW),
    ("DpadUp", UP),
    ("DpadDown", DOWN),
    ("DpadLeft", LEFT),
    ("DpadRight", RIGHT),
];
const AXES: [&str; 6] = ["LT", "RT", "MoveLeft", "MoveRight", "MoveDown", "MoveUp"];

/// Mouse wheel pseudo virtual keys (unassigned Windows VK codes 0x0E and 0x0F).
const WHEEL_UP: u8 = 0x0E;
const WHEEL_DOWN: u8 = 0x0F;
/// One wheel notch (`WHEEL_DELTA`).
const WHEEL_DELTA: i32 = 120;
/// Each wheel notch pulses for 70 ms with a 40 ms gap between queued notches.
const WHEEL_PULSE_MS: u64 = 70;
const WHEEL_GAP_MS: u64 = 40;
/// Cap queued notches so a fast spin does not replay for seconds.
const WHEEL_QUEUE_MAX: usize = 16;

/// Turns wheel deltas into timed pseudo-key presses.
#[derive(Default)]
struct Wheel {
    rest: i32,
    queue: std::collections::VecDeque<u8>,
    now: Option<(u8, u64)>,
    free_at: u64,
}

impl Wheel {
    fn scroll(&mut self, delta: i32) {
        if delta != 0 && self.rest != 0 && (delta < 0) != (self.rest < 0) {
            self.rest = 0;
        }
        self.rest = self.rest.saturating_add(delta);
        let key = if self.rest > 0 { WHEEL_UP } else { WHEEL_DOWN };
        let n = (self.rest / WHEEL_DELTA).unsigned_abs() as usize;
        self.rest %= WHEEL_DELTA;
        for _ in 0..n {
            if self.queue.len() < WHEEL_QUEUE_MAX {
                self.queue.push_back(key);
            }
        }
    }

    fn poll(&mut self, ms: u64) -> Option<u8> {
        if let Some((key, until)) = self.now {
            if ms < until {
                return Some(key);
            }
            self.now = None;
            self.free_at = until + WHEEL_GAP_MS;
        }
        if ms >= self.free_at
            && let Some(key) = self.queue.pop_front()
        {
            self.now = Some((key, ms + WHEEL_PULSE_MS));
            return Some(key);
        }
        None
    }
}

fn wheel() -> std::sync::MutexGuard<'static, Wheel> {
    static WHEEL: OnceLock<Mutex<Wheel>> = OnceLock::new();
    WHEEL
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Records a `WM_MOUSEWHEEL` delta while MnK is enabled and the game window is foreground.
pub(crate) fn wheel_scroll(hwnd: HWND, delta: i32) {
    if enabled() && unsafe { wm::GetForegroundWindow() } == hwnd {
        wheel().scroll(delta);
    }
}

struct Bindings {
    buttons: Vec<(u8, u32)>,
    axes: [Vec<u8>; 6],
    sensitivity: f32,
}

fn key(name: &str) -> Option<u8> {
    let name = name.trim().to_ascii_uppercase();
    if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(name.as_bytes()[0]);
    }
    if let Some(hex) = name.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16)
            .ok()
            .filter(|v| *v > 0 && *v < 255);
    }
    Some(match name.as_str() {
        "MOUSE1" => 1,
        "MOUSE2" => 2,
        "MOUSE3" => 4,
        "MOUSE4" => 5,
        "MOUSE5" => 6,
        "WHEELUP" => WHEEL_UP,
        "WHEELDOWN" => WHEEL_DOWN,
        "BACKSPACE" => 8,
        "TAB" => 9,
        "ENTER" => 13,
        "SHIFT" => 16,
        "CTRL" => 17,
        "ALT" => 18,
        "ESC" => 27,
        "SPACE" => 32,
        "LEFT" => 37,
        "UP" => 38,
        "RIGHT" => 39,
        "DOWN" => 40,
        _ => return None,
    })
}

fn parse(file: &str) -> Result<Bindings, String> {
    let mut b = Bindings {
        buttons: Vec::new(),
        axes: Default::default(),
        sensitivity: 0.045,
    };
    for (i, line) in file.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = || format!("Invalid binding on line {}: {}", i + 1, line);
        let (out, input) = line.split_once('=').ok_or_else(err)?;
        let out = out.trim();
        if out.eq_ignore_ascii_case("Sensitivity") {
            b.sensitivity = input
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|s| s.is_finite() && *s > 0.0)
                .ok_or_else(err)?;
            continue;
        }
        let keys = input
            .split(',')
            .map(|k| key(k).ok_or_else(err))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some((_, bit)) = BUTTONS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(out))
        {
            b.buttons.extend(keys.into_iter().map(|k| (k, *bit)));
        } else {
            let index = AXES
                .iter()
                .position(|s| s.eq_ignore_ascii_case(out))
                .ok_or_else(err)?;
            b.axes[index].extend(keys);
        }
    }
    Ok(b)
}

/// Writes the default `bindings.ini` to `file` only if nothing is there (`create_new`),
/// never overwriting an existing user file.
pub(crate) fn ensure_default_bindings(file: &Path) -> std::io::Result<()> {
    if let Some(parent) = file.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)
    {
        Ok(mut new) => new.write_all(DEFAULT_BINDINGS.as_bytes()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

/// Resolves the `bindings.ini` location:
/// 1. `VICTORY_MNK=0`: disabled (`None`).
/// 2. `VICTORY_MNK_BINDINGS`: explicit path (not auto-created or overwritten).
/// 3. `<VICTORY_DATA_DIR>\bindings.ini` when `VICTORY_DATA_DIR` is set.
/// 4. `%LOCALAPPDATA%\victory-rx580\bindings.ini` otherwise (matching our fork's state dir).
///
/// For (3) and (4), writes the default `bindings.ini` only if the file does not exist yet.
pub(crate) fn bindings_path() -> Option<PathBuf> {
    if std::env::var_os("VICTORY_MNK").is_some_and(|v| v == "0") {
        return None;
    }
    if let Some(explicit) = std::env::var_os("VICTORY_MNK_BINDINGS").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(explicit));
    }
    let dir = std::env::var_os("VICTORY_DATA_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .filter(|v| !v.is_empty())
                .map(|base| PathBuf::from(base).join("victory-rx580"))
        })?;
    let file = dir.join("bindings.ini");
    if let Err(e) = ensure_default_bindings(&file) {
        tracing::warn!(path = %file.display(), error = %e, "could not write default bindings.ini");
    }
    Some(file)
}

fn load() -> Option<Bindings> {
    let file = bindings_path()?;
    match std::fs::read_to_string(&file)
        .map_err(|e| format!("{}: {e}", file.display()))
        .and_then(|s| parse(&s))
    {
        Ok(b) => {
            tracing::info!(path = %file.display(), "loaded mouse and keyboard bindings");
            Some(b)
        }
        Err(e) => {
            eprintln!("Mouse and keyboard disabled: {e}");
            None
        }
    }
}

fn config() -> Option<Arc<Bindings>> {
    static CONFIG: OnceLock<Option<Arc<Bindings>>> = OnceLock::new();
    CONFIG.get_or_init(|| load().map(Arc::new)).clone()
}

/// Ensures `bindings.ini` is initialized and loaded, returning its path if active.
pub(crate) fn init() -> Option<PathBuf> {
    let path = bindings_path()?;
    config().map(|_| path)
}

/// The keys bound to each gamepad control, first choice first, for keyboard button prompts;
/// `None` while mouse and keyboard is off. The right stick is driven by the mouse, so it has none.
pub(crate) fn prompt_keys() -> Option<Vec<(PadControl, Vec<u8>)>> {
    config().map(|b| bound_controls(&b))
}

fn bound_controls(b: &Bindings) -> Vec<(PadControl, Vec<u8>)> {
    const BUTTON_CONTROLS: [(u32, PadControl); 14] = [
        (A, PadControl::A),
        (B, PadControl::B),
        (X, PadControl::X),
        (Y, PadControl::Y),
        (LEFT_SHOULDER, PadControl::LeftShoulder),
        (RIGHT_SHOULDER, PadControl::RightShoulder),
        (LEFT_STICK, PadControl::LeftStick),
        (RIGHT_STICK, PadControl::RightStick),
        (MENU, PadControl::Menu),
        (VIEW, PadControl::View),
        (UP, PadControl::Up),
        (DOWN, PadControl::Down),
        (LEFT, PadControl::Left),
        (RIGHT, PadControl::Right),
    ];
    const AXIS_CONTROLS: [PadControl; 6] = [
        PadControl::LeftTrigger,
        PadControl::RightTrigger,
        PadControl::LeftStickLeft,
        PadControl::LeftStickRight,
        PadControl::LeftStickDown,
        PadControl::LeftStickUp,
    ];
    let buttons = BUTTON_CONTROLS.iter().map(|&(bit, control)| {
        let keys = b
            .buttons
            .iter()
            .filter(|&&(_, on)| on == bit)
            .map(|&(key, _)| key);
        (control, keys.collect())
    });
    let axes = AXIS_CONTROLS
        .iter()
        .zip(&b.axes)
        .map(|(&control, keys)| (control, keys.clone()));
    buttons.chain(axes).collect()
}

/// The `(virtual_key, button_bit)` pairs from `bindings.ini`, or `None` if disabled.
#[cfg_attr(test, allow(dead_code))]
pub(crate) fn bound_buttons() -> Option<Vec<(u8, u32)>> {
    config().map(|b| b.buttons.clone())
}

/// Polls any queued `WheelUp` / `WheelDown` bindings into button bits for the native mouse path.
pub(crate) fn sample_wheel_buttons() -> u32 {
    let Some(b) = config() else {
        return 0;
    };
    static START: OnceLock<Instant> = OnceLock::new();
    let now = Instant::now();
    let ms = now.duration_since(*START.get_or_init(|| now)).as_millis() as u64;
    let Some(wheel_key) = wheel().poll(ms) else {
        return 0;
    };
    b.buttons
        .iter()
        .filter(|&&(vk, _)| vk == wheel_key)
        .fold(0, |v, &(_, bit)| v | bit)
}

pub(crate) fn enabled() -> bool {
    config().is_some()
}

fn mouse_sens_scale() -> f32 {
    static SCALE: OnceLock<f32> = OnceLock::new();
    *SCALE.get_or_init(|| {
        std::env::var("VICTORY_MOUSE_SENS")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(1.0)
    })
}

fn mouse_invert_y() -> bool {
    static INV: OnceLock<bool> = OnceLock::new();
    *INV.get_or_init(|| std::env::var_os("VICTORY_MOUSE_INVERT_Y").is_some_and(|v| v == "1"))
}

#[derive(Default)]
struct Mouse {
    window: usize,
    velocity: [f32; 2],
    stick: [f32; 2],
    last: Option<Instant>,
    last_motion: Option<Instant>,
    centered: bool,
}

fn mouse() -> std::sync::MutexGuard<'static, Mouse> {
    static STATE: OnceLock<Mutex<Mouse>> = OnceLock::new();
    STATE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

// Sample cursor displacement on the input polling thread, independently of frame delivery.
fn recenter(hwnd: HWND, centered: bool) -> Option<[i32; 2]> {
    if crate::modules::lifecycle::mouse_dragging() {
        return None;
    }
    let mut rect = RECT::default();
    let mut cursor = POINT::default();
    unsafe {
        if wm::GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return None;
        }
        let mut top_left = POINT { x: 0, y: 0 };
        let mut bottom_right = POINT {
            x: rect.right,
            y: rect.bottom,
        };
        if windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut top_left) == 0
            || windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut bottom_right) == 0
            || wm::GetCursorPos(&mut cursor) == 0
            || wm::GetForegroundWindow() != hwnd
        {
            return None;
        }
        // Do not pull the cursor from the title bar or outside the client area
        // before mouse look is already centered.
        if !centered
            && (cursor.x < top_left.x
                || cursor.x >= bottom_right.x
                || cursor.y < top_left.y
                || cursor.y >= bottom_right.y)
        {
            return None;
        }
        let center = POINT {
            x: top_left.x + (bottom_right.x - top_left.x) / 2,
            y: top_left.y + (bottom_right.y - top_left.y) / 2,
        };
        let delta = [cursor.x - center.x, cursor.y - center.y];
        if delta != [0, 0] && wm::SetCursorPos(center.x, center.y) == 0 {
            return None;
        }
        Some(delta)
    }
}

impl Mouse {
    fn update_look(
        &mut self,
        delta: [i32; 2],
        now: Instant,
        elapsed: Duration,
        sensitivity: f32,
        invert_y: bool,
    ) {
        if delta != [0, 0] {
            self.last_motion = Some(now);
        }
        if self
            .last_motion
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(40))
        {
            self.velocity = [0.0; 2];
            self.stick = [0.0; 2];
            return;
        }
        let seconds = elapsed.as_secs_f32();
        let weight = 1.0 - (-seconds / 0.020).exp();
        let dy = if invert_y {
            delta[1] as f32
        } else {
            -(delta[1] as f32)
        };
        // Filter velocity before limiting it. Clamping bursts first loses motion at low FPS.
        for (v, d) in self.velocity.iter_mut().zip([delta[0] as f32, dy]) {
            let target = d * sensitivity * 0.008 / seconds;
            *v += weight * (target - *v);
        }
        let length = self.velocity[0].hypot(self.velocity[1]);
        if length <= 0.001 {
            self.stick = [0.0; 2];
        } else {
            // Map small movements beyond the controller dead zone, retaining direction.
            let gain = (0.24 + 0.76 * length.min(1.0)) / length;
            self.stick = self.velocity.map(|v| v * gain);
        }
    }
}

pub(super) fn sample() -> Option<PadState> {
    let b = config()?;
    let mut m = mouse();
    if crate::modules::lifecycle::mouse_dragging() {
        *m = Mouse::default();
        *wheel() = Wheel::default();
        CAPTURED.store(false, Relaxed);
        return Some(PadState::default());
    }
    let hwnd = unsafe { wm::GetForegroundWindow() };
    let mut pid = 0;
    unsafe { wm::GetWindowThreadProcessId(hwnd, &mut pid) };
    if hwnd.is_null() || pid != std::process::id() {
        *m = Mouse::default();
        *wheel() = Wheel::default();
        CAPTURED.store(false, Relaxed);
        return Some(PadState::default());
    }
    if m.window != hwnd as usize {
        *m = Mouse {
            window: hwnd as usize,
            ..Default::default()
        };
    }
    let now = Instant::now();
    let elapsed = m
        .last
        .map_or(Duration::from_millis(8), |last| now.duration_since(last));
    if elapsed >= Duration::from_millis(8) {
        let displacement = recenter(hwnd, m.centered);
        let delta = if m.centered {
            displacement.unwrap_or_default()
        } else {
            [0, 0]
        };
        m.centered = displacement.is_some();
        CAPTURED.store(m.centered, Relaxed);
        m.update_look(
            delta,
            now,
            elapsed,
            b.sensitivity * mouse_sens_scale(),
            mouse_invert_y(),
        );
        m.last = Some(now);
    }
    static START: OnceLock<Instant> = OnceLock::new();
    let ms = now.duration_since(*START.get_or_init(|| now)).as_millis() as u64;
    let wheel_key = wheel().poll(ms);
    // Mouse buttons combine GetAsyncKeyState with the window-thread latched bits so
    // brief clicks aren't missed between 8 ms polls and LT+RT can be held together.
    let held = |vk: u8| match vk {
        WHEEL_UP | WHEEL_DOWN => wheel_key == Some(vk),
        _ => {
            let down = (unsafe { GetAsyncKeyState(vk.into()) }) < 0;
            if is_mouse_button(vk) {
                down || latched(vk)
            } else {
                down
            }
        }
    };
    let axes = b
        .axes
        .each_ref()
        .map(|keys| u8::from(keys.iter().copied().any(held)) as f32);
    Some(PadState {
        buttons: b
            .buttons
            .iter()
            .filter(|(vk, _)| held(*vk))
            .fold(0, |v, (_, bit)| v | bit),
        left_trigger: axes[0],
        right_trigger: axes[1],
        left_x: axes[3] - axes[2],
        left_y: axes[5] - axes[4],
        right_x: m.stick[0],
        right_y: m.stick[1],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts_name_the_bound_keys() {
        let b = parse("A = Shift, Enter\nRT = Mouse1\nMoveUp = W").unwrap();
        let keys = bound_controls(&b);
        let of = |control| {
            keys.iter()
                .find(|(c, _)| *c == control)
                .map(|(_, k)| k.clone())
        };
        assert_eq!(of(PadControl::A), Some(vec![16, 13]));
        assert_eq!(of(PadControl::RightTrigger), Some(vec![1]));
        assert_eq!(of(PadControl::LeftStickUp), Some(vec![b'W']));
        assert_eq!(of(PadControl::B), Some(vec![]));
        assert_eq!(of(PadControl::RightStickUp), None, "the mouse");
    }

    #[test]
    fn continuous_motion_and_release() {
        let mut m = Mouse::default();
        let start = Instant::now();
        let dt = Duration::from_millis(8);
        m.update_look([1, 0], start, dt, 0.135, false);
        assert!(m.stick[0] > 0.24);
        for i in 1..12 {
            m.update_look([20, -20], start + dt * i, dt, 0.135, false);
        }
        assert!((m.stick[0] - m.stick[1]).abs() < 0.001);
        assert!((m.stick[0].hypot(m.stick[1]) - 1.0).abs() < 0.001);
        m.update_look([0, 0], start + dt * 12, dt, 0.135, false);
        assert!(m.stick[0] > 0.0);
        m.update_look([0, 0], start + dt * 17, dt, 0.135, false);
        assert_eq!(m.stick, [0.0; 2]);
    }

    #[test]
    fn shipped_profile_maps_triggers_and_vehicle() {
        let b = parse(DEFAULT_BINDINGS).unwrap();
        assert_eq!(b.axes[1], [1]);
        assert_eq!(b.axes[0], [2]);
        assert!(b.buttons.contains(&(b'F', Y)));
        assert!(parse("RT=NotAKey").is_err());
    }

    #[test]
    fn default_bindings_never_overwrites_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("bindings.ini");
        ensure_default_bindings(&file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), DEFAULT_BINDINGS);

        let custom = "RT = Mouse2\nLT = Mouse1\n";
        std::fs::write(&file, custom).unwrap();
        ensure_default_bindings(&file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), custom);
    }

    #[test]
    fn mouse_button_latching_holds_lt_and_rt_together() {
        forget_buttons();
        assert!(note_button(wm::WM_LBUTTONDOWN, 0));
        assert!(note_button(wm::WM_RBUTTONDOWN, 0));
        assert!(latched(1));
        assert!(latched(2));
        assert!(note_button(wm::WM_LBUTTONUP, 0));
        assert!(!latched(1));
        assert!(latched(2));
        forget_buttons();
        assert!(!latched(2));
    }

    #[test]
    fn wheel_names_parse_and_bind() {
        let b = parse("DpadUp = Up, WheelUp\nDpadDown = wheeldown").unwrap();
        assert!(b.buttons.contains(&(WHEEL_UP, UP)));
        assert!(b.buttons.contains(&(WHEEL_DOWN, DOWN)));
        assert!(b.buttons.contains(&(38, UP)));
        assert!(key("0x0E").is_some_and(|v| v == WHEEL_UP));
    }

    #[test]
    fn wheel_notch_is_one_pulse_then_gap() {
        let mut w = Wheel::default();
        w.scroll(120);
        assert_eq!(w.poll(1000), Some(WHEEL_UP));
        assert_eq!(w.poll(1069), Some(WHEEL_UP));
        assert_eq!(w.poll(1070), None);
        w.scroll(-240);
        assert_eq!(w.poll(1080), None);
        assert_eq!(w.poll(1110), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1179), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1180), None);
        assert_eq!(w.poll(1219), None);
        assert_eq!(w.poll(1220), Some(WHEEL_DOWN));
        assert_eq!(w.poll(1290), None);
        assert_eq!(w.poll(2000), None);
    }

    #[test]
    fn wheel_fractions_add_up_and_reversal_drops_them() {
        let mut w = Wheel::default();
        w.scroll(60);
        assert_eq!(w.poll(0), None);
        w.scroll(60);
        assert_eq!(w.poll(0), Some(WHEEL_UP));
        let mut w = Wheel::default();
        w.scroll(100);
        w.scroll(-100);
        assert_eq!(w.poll(0), None);
        let mut w = Wheel::default();
        w.scroll(120 * 100);
        assert_eq!(w.queue.len(), WHEEL_QUEUE_MAX);
    }
}
