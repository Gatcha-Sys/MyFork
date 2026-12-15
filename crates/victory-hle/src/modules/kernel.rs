//! Overrides of shared Windows APIs whose console meaning differs.
//!
//! Only the differences live here; everything else passes through to the
//! host (see `HostPolicy`).
#![allow(non_snake_case)]
// Title code calls these through its import table, passing pointers the real
// API would trust.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::{CStr, c_char, c_void};

use crate::{HleModule, HostPolicy, hle_export, registry, runtime};

/// `GetModuleHandleW(NULL)` must return the title's image, not our exe;
/// title images and our console modules are found by name.
pub extern "system" fn GetModuleHandleW(name: *const u16) -> *mut c_void {
    if name.is_null() {
        return runtime::main_image().unwrap_or(0) as *mut c_void;
    }
    find_module(&wide(name), false).unwrap_or_else(|| host::get_module_handle_w(name))
}

/// See [`GetModuleHandleW`].
pub extern "system" fn GetModuleHandleA(name: *const u8) -> *mut c_void {
    if name.is_null() {
        return runtime::main_image().unwrap_or(0) as *mut c_void;
    }
    find_module(&narrow(name), false).unwrap_or_else(|| host::get_module_handle_a(name))
}

/// A NUL-terminated string from the title.
fn narrow(text: *const u8) -> String {
    // SAFETY: the title passes a NUL-terminated string.
    unsafe { CStr::from_ptr(text.cast()) }
        .to_string_lossy()
        .into_owned()
}

/// See [`narrow`].
fn wide(text: *const u16) -> String {
    // SAFETY: the title passes a NUL-terminated string.
    unsafe {
        let len = (0..).take_while(|&i| *text.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(text, len))
    }
}

/// A title image's path is its original file, not our cache copy;
/// `NULL` means the title's exe.
pub extern "system" fn GetModuleFileNameW(module: *mut c_void, out: *mut u16, size: u32) -> u32 {
    let Some(path) = title_path(module) else {
        return host::get_module_file_name_w(module, out, size);
    };
    let wide: Vec<u16> = path.encode_utf16().collect();
    copy_truncated(&wide, title_buffer(out, size))
}

/// See [`GetModuleFileNameW`].
pub extern "system" fn GetModuleFileNameA(module: *mut c_void, out: *mut u8, size: u32) -> u32 {
    let Some(path) = title_path(module) else {
        return host::get_module_file_name_a(module, out, size);
    };
    copy_truncated(path.as_bytes(), title_buffer(out, size))
}

/// The title's buffer of `size` elements; none for a null pointer (a slice
/// may not start at null, even an empty one, so `(NULL, 0)` would be
/// undefined behaviour).
fn title_buffer<'a, T>(out: *mut T, size: u32) -> &'a mut [T] {
    if out.is_null() {
        return &mut [];
    }
    // SAFETY: the title passes a buffer of `size` elements.
    unsafe { std::slice::from_raw_parts_mut(out, size as usize) }
}

fn title_path(module: *mut c_void) -> Option<String> {
    let base = if module.is_null() {
        runtime::main_image()?
    } else {
        module as usize
    };
    Some(runtime::image_path(base)?.to_string_lossy().into_owned())
}

/// `GetModuleFileName`'s contract: copy with a NUL; if it does not fit,
/// truncate to the buffer, report `ERROR_INSUFFICIENT_BUFFER` and return
/// the buffer size.
fn copy_truncated<T: Copy + Default>(text: &[T], out: &mut [T]) -> u32 {
    let Some(room) = out.len().checked_sub(1) else {
        host::set_last_error(ERROR_INSUFFICIENT_BUFFER);
        return 0;
    };
    let n = text.len().min(room);
    out[..n].copy_from_slice(&text[..n]);
    out[n] = T::default();
    if n < text.len() {
        host::set_last_error(ERROR_INSUFFICIENT_BUFFER);
        return out.len() as u32;
    }
    n as u32
}

const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

/// Console-only DLLs we implement load as a pseudo handle (titles load
/// `xgameruntime.dll` this way), the title's DLLs as the images we map
/// (on first use if nothing imports them); anything else loads on the host.
pub extern "system" fn LoadLibraryExA(
    name: *const u8,
    file: *mut c_void,
    flags: u32,
) -> *mut c_void {
    if !name.is_null()
        && let Some(handle) = find_module(&narrow(name), runs_code(flags))
    {
        return handle;
    }
    host::load_library_ex_a(name, file, flags)
}

/// See [`LoadLibraryExA`].
pub extern "system" fn LoadLibraryExW(
    name: *const u16,
    file: *mut c_void,
    flags: u32,
) -> *mut c_void {
    if !name.is_null()
        && let Some(handle) = find_module(&wide(name), runs_code(flags))
    {
        return handle;
    }
    host::load_library_ex_w(name, file, flags)
}

/// False for loads as data or resources (`DONT_RESOLVE_DLL_REFERENCES`,
/// `LOAD_LIBRARY_AS_DATAFILE(_EXCLUSIVE)`, `AS_IMAGE_RESOURCE`): those run
/// no code, so a title DLL we have not mapped can go to the host.
fn runs_code(flags: u32) -> bool {
    flags & (0x1 | 0x2 | 0x20 | 0x40) == 0
}

pub extern "system" fn LoadLibraryA(name: *const u8) -> *mut c_void {
    LoadLibraryExA(name, std::ptr::null_mut(), 0)
}

pub extern "system" fn LoadLibraryW(name: *const u16) -> *mut c_void {
    LoadLibraryExW(name, std::ptr::null_mut(), 0)
}

/// Looks up our implementations behind a pseudo handle; real modules go to
/// the host.
pub extern "system" fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void {
    // `NULL` is the process's exe, which for the title is its own image.
    let module = if module.is_null() {
        runtime::main_image().unwrap_or(0) as *mut c_void
    } else {
        module
    };
    let Some(m) = registry().iter().find(|m| handle(m) == module) else {
        return host_override(module, name).unwrap_or_else(|| host::get_proc_address(module, name));
    };
    // Values below 0x10000 are ordinals; we export by name only.
    if (name as usize) < 0x1_0000 {
        tracing::warn!(
            module = m.name,
            ordinal = name as usize,
            "GetProcAddress by ordinal"
        );
        return std::ptr::null_mut();
    }
    // SAFETY: not an ordinal, so the title passes a NUL-terminated name.
    let name = unsafe { CStr::from_ptr(name.cast()) }.to_string_lossy();
    match m.exports.iter().find(|e| e.name == name) {
        Some(e) => e.address as *mut c_void,
        None => {
            tracing::warn!(module = m.name, %name, "GetProcAddress: not implemented");
            std::ptr::null_mut()
        }
    }
}

/// What a host module's `name` (or ordinal) is bound to at import binding
/// when we override it: a title that looks a function up by name must not
/// get past our overrides (the network guard, path rewriting).
fn host_override(module: *mut c_void, name: *const u8) -> Option<*mut c_void> {
    if module.is_null() || runtime::image_path(module as usize).is_some() {
        return None;
    }
    let symbol = if (name as usize) < 0x1_0000 {
        format!("#{}", name as usize)
    } else {
        narrow(name)
    };
    let mut path = [0u16; 260];
    let len = host::get_module_file_name_w(module, path.as_mut_ptr(), path.len() as u32) as usize;
    let path = String::from_utf16_lossy(&path[..len.min(path.len())]);
    let file = path.rsplit('\\').next()?;
    crate::registry::lookup(file, &symbol).map(|address| address as *mut c_void)
}

/// Our pseudo modules and the title's images stay loaded: `LoadLibrary`
/// took no reference on them, so the host's count must not drop.
pub extern "system" fn FreeLibrary(module: *mut c_void) -> i32 {
    if registry().iter().any(|m| handle(m) == module)
        || runtime::image_path(module as usize).is_some()
    {
        return 1;
    }
    host::free_library(module)
}

/// Title images hear of thread starts and ends from us, not from the
/// Windows loader (`victory_loader::disable_thread_calls`).
pub extern "system" fn DisableThreadLibraryCalls(module: *mut c_void) -> i32 {
    host::disable_thread_library_calls(module)
}

/// Title debug output goes to our log (no debugger needs to be attached).
pub extern "system" fn OutputDebugStringA(text: *const u8) {
    if !text.is_null() {
        let text = narrow(text);
        host::note_title_output(text.trim());
        tracing::info!(target: "title", "{}", text.trim_end());
    }
}

/// See [`OutputDebugStringA`].
pub extern "system" fn OutputDebugStringW(text: *const u16) {
    if !text.is_null() {
        let text = wide(text);
        host::note_title_output(text.trim());
        tracing::info!(target: "title", "{}", text.trim_end());
    }
}

/// The CRT's `exit`, through which the title's entry point returns: logs
/// the code and the caller, then exits on the host.
pub extern "C" fn exit(code: i32) -> ! {
    tracing::warn!(code, from = %host::callers(), "title exits");
    host::exit(code)
}

/// The CRT's `abort` (also reached from `terminate`): logged like [`exit`].
pub extern "C" fn abort() -> ! {
    tracing::error!(from = %host::callers(), "title aborts");
    host::abort()
}

/// The CRT's `terminate` and the STL's invalid-argument exit: logged, then
/// the host's `abort`.
pub extern "C" fn terminate() -> ! {
    tracing::error!(from = %host::callers(), "title calls terminate");
    host::abort()
}

/// See [`terminate`].
pub extern "C" fn _invalid_parameter_noinfo_noreturn() -> ! {
    tracing::error!(from = %host::callers(), "title passed an invalid parameter");
    host::abort()
}

/// The title's unhandled-exception filter. Ours stands in front of it and
/// reports the crash first; the title still gets its own back.
static TITLE_FILTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub extern "system" fn SetUnhandledExceptionFilter(filter: usize) -> usize {
    host::set_unhandled_exception_filter(report_unhandled);
    TITLE_FILTER.swap(filter, std::sync::atomic::Ordering::AcqRel)
}

extern "system" fn report_unhandled(info: *const c_void) -> i32 {
    host::report_unhandled(info);
    match TITLE_FILTER.load(std::sync::atomic::Ordering::Acquire) {
        0 => 0, // EXCEPTION_CONTINUE_SEARCH
        filter => {
            type Filter = extern "system" fn(*const c_void) -> i32;
            // SAFETY: the title registered this filter.
            let filter: Filter = unsafe { std::mem::transmute(filter) };
            filter(info)
        }
    }
}

/// See [`exit`]; only the current process is logged.
pub extern "system" fn TerminateProcess(process: *mut c_void, code: u32) -> i32 {
    if process as isize == -1 {
        tracing::warn!(code, from = %host::callers(), "title terminates the process");
    }
    host::terminate_process(process, code)
}

/// The pseudo handle of one of our modules: its address, never a real image.
fn handle(m: &HleModule) -> *mut c_void {
    m as *const HleModule as *mut c_void
}

/// The title's images and our console modules by name; `None` leaves the
/// name to the host, which only DLLs `HostPolicy` passes through get (as at
/// import binding); others fail. With `load`, a title DLL not mapped yet is
/// mapped now.
fn find_module(path: &str, load: bool) -> Option<*mut c_void> {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    // As the Windows loader does, a name without extension means a DLL.
    let file = if file.contains('.') {
        file.to_owned()
    } else {
        format!("{file}.dll")
    };
    // Loads go through the title DLL loader first: it waits for a DLL that
    // another thread is still initialising, as the Windows loader lock does.
    if load {
        match runtime::load_title_dll(&file) {
            Ok(Some(base)) => return Some(base as *mut c_void),
            Ok(None) => {}
            // Not the host: it would load the unpatched DLL from the title's folder.
            Err(error) => {
                tracing::error!(dll = file, %error, "mapping a title DLL failed");
                host::set_last_error(ERROR_MOD_NOT_FOUND);
                return Some(std::ptr::null_mut());
            }
        }
    }
    if let Some(base) = runtime::image_named(&file) {
        return Some(base as *mut c_void);
    }
    // DLLs the host has too are real host modules, whatever `--strict` says.
    let host_dll = HostPolicy::default().allows(&file);
    if !host_dll && let Some(m) = registry().iter().find(|m| m.serves(&file)) {
        if load {
            tracing::info!(dll = file, "loaded as a pseudo module");
        }
        return Some(handle(m));
    }
    if host_dll {
        return None;
    }
    // Any other host DLL (wininet, urlmon, ...) is beyond what we guard, and
    // the console does not have it.
    refuse(&file);
    host::set_last_error(ERROR_MOD_NOT_FOUND);
    Some(std::ptr::null_mut())
}

/// Logs a DLL name the title is refused, once.
fn refuse(file: &str) {
    static REFUSED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let file = file.to_ascii_lowercase();
    let mut refused = REFUSED.lock().unwrap_or_else(|e| e.into_inner());
    if !refused.contains(&file) {
        tracing::warn!(dll = file, "a host DLL outside the host policy: refused");
        refused.push(file);
    }
}

const ERROR_MOD_NOT_FOUND: u32 = 126;

/// The title's argument list: the program, then what was given after `--`.
/// The host's own would be ours (`victory run <exe> ...`), and the title
/// looks at fixed places in it (`-skipToIIS` only as the first argument).
struct TitleArgv {
    count: std::cell::UnsafeCell<i32>,
    list: std::cell::UnsafeCell<*mut *mut c_char>,
}

// SAFETY: never written here after it was made; the title's C runtime start
// reads it once, on one thread.
unsafe impl Send for TitleArgv {}
// SAFETY: as above.
unsafe impl Sync for TitleArgv {}

/// Kept for the whole run: the title holds on to the pointers.
fn title_argv(program: &str, args: &[String]) -> TitleArgv {
    let list: Vec<*mut c_char> = std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .filter_map(|a| std::ffi::CString::new(a).ok())
        .map(std::ffi::CString::into_raw)
        .collect();
    let count = list.len() as i32;
    // `argv[argc]` is null.
    let list: Box<[*mut c_char]> = list.into_iter().chain(Some(std::ptr::null_mut())).collect();
    TitleArgv {
        count: count.into(),
        list: Box::leak(list).as_mut_ptr().into(),
    }
}

fn argv() -> &'static TitleArgv {
    static ARGV: std::sync::OnceLock<TitleArgv> = std::sync::OnceLock::new();
    ARGV.get_or_init(|| {
        // The program's name stays what the host says (as it was before).
        let program = std::env::args_os().next().unwrap_or_default();
        let args = runtime::title_args();
        tracing::info!(?args, "the title's arguments");
        title_argv(&program.to_string_lossy(), args)
    })
}

/// See [`TitleArgv`].
pub extern "C" fn __p___argc() -> *mut i32 {
    argv().count.get()
}

/// See [`TitleArgv`].
pub extern "C" fn __p___argv() -> *mut *mut *mut c_char {
    argv().list.get()
}

/// The title's thread priorities, but for the lowest two, which become
/// "below normal". Six of the title's threads run at "idle", the streaming
/// pager's among them; on the console they have what the rest of the title
/// leaves of its cores. A PC's processors are also wanted by other programs
/// and by our own workers (sixteen when pipelines are made): with every
/// one of them busy such a thread ran once in four seconds or so, when the
/// host's scheduler took pity, and the loading that waits for it with it
/// (run stream-3: loads seen to be done 1.1 s late on average, 4.8 s at
/// worst). `VICTORY_TITLE_PRIORITIES=0`: as the title sets them.
fn title_priority(asked: i32) -> i32 {
    const IDLE: i32 = -15;
    const LOWEST: i32 = -2;
    const BELOW_NORMAL: i32 = -1;
    match asked {
        IDLE..=LOWEST => BELOW_NORMAL,
        other => other,
    }
}

/// A title thread that asks for "highest" gets `most` instead.
fn highest_at(asked: i32, most: i32) -> i32 {
    const HIGHEST: i32 = 2;
    if asked == HIGHEST { most } else { asked }
}

/// `VICTORY_TITLE_HIGHEST=<-2..1>`: the priority the title's "highest"
/// threads run at (as the title sets them without it). Six or seven of its
/// job threads are, and they keep polling for jobs: on a processor with six
/// cores they hold all of them, and the thread that submits (above normal)
/// and the relay's and list threads (normal), which the frame waits for,
/// run when the host's scheduler takes pity, every four seconds or so
/// (2026-11-29, i5-9600K: 22 frozen lines of 32 in four minutes, none of
/// 30 in the next ones with five of them at -1).
fn title_highest() -> Option<i32> {
    static MOST: std::sync::OnceLock<Option<i32>> = std::sync::OnceLock::new();
    *MOST.get_or_init(|| {
        let most = std::env::var("VICTORY_TITLE_HIGHEST").ok()?.trim().parse::<i32>().ok()?;
        (-2..=1).contains(&most).then_some(most)
    })
}

/// Caps non-time-critical title thread priorities `0..=2` to `most`
/// (`VICTORY_TITLE_PRIORITY_MAX=<0..2>`, default 2 = uncapped; ported from
/// `victory-low-end` `738b5f9c` to prevent 5–15 s freezes on 4c/6c CPUs when
/// high-priority title spin-workers starve `victory-list-*` and `victory-submit`).
fn cap_title_priority(asked: i32, most: i32) -> i32 {
    const HIGHEST: i32 = 2;
    if (0..=HIGHEST).contains(&asked) {
        asked.min(most)
    } else {
        asked
    }
}

fn title_priority_max() -> i32 {
    static MOST: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *MOST.get_or_init(|| {
        std::env::var("VICTORY_TITLE_PRIORITY_MAX")
            .ok()
            .and_then(|v| v.trim().parse::<i32>().ok())
            .map_or(2, |v| v.clamp(0, 2))
    })
}

/// [`title_priority`].
pub extern "system" fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32 {
    static AS_SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let as_set = *AS_SET.get_or_init(|| std::env::var_os("VICTORY_TITLE_PRIORITIES").is_some_and(|v| v == "0"));
    const HIGHEST: i32 = 2;
    let asked = priority;
    let priority = if as_set { priority } else { title_priority(priority) };
    let priority = cap_title_priority(priority, title_priority_max());
    let priority = title_highest().map_or(priority, |most| highest_at(priority, most));
    // A "highest" thread is kept for the live `@title_highest` (12-04 hitches).
    #[cfg(windows)]
    let priority = if asked == HIGHEST {
        victory_gpu::title_highest_thread(thread as usize, priority);
        victory_gpu::title_highest_now(priority)
    } else if (-15..=-2).contains(&asked) {
        // An "idle" or "lowest" thread is kept for the live `@title_low` (12-10 sound).
        victory_gpu::title_low_thread(thread as usize, priority);
        victory_gpu::title_low_now(priority)
    } else {
        priority
    };
    #[cfg(windows)]
    if thread == (-2isize as *mut c_void) && victory_gpu::denormals_on() {
        enable_ftz_daz_current_thread();
    }
    #[cfg(not(windows))]
    let _ = (asked, HIGHEST);
    // SAFETY: the title passes a thread handle.
    unsafe { windows_sys::Win32::System::Threading::SetThreadPriority(thread, priority) }
}

/// Sets x86_64 SSE Flush-To-Zero (FTZ, bit 15 = `0x8000`) and Denormals-Are-Zero
/// (DAZ, bit 6 = `0x0040`) in MXCSR on the calling thread, matching Xbox Series
/// console denormal handling (ported from `larp-gtx-edition`, GPL-3, commit
/// `e97fe39`, `crates/larp-hle/src/modules/placement.rs`).
#[cfg(target_arch = "x86_64")]
#[inline]
fn read_mxcsr() -> u32 {
    let mut csr: u32 = 0;
    // SAFETY: reads the calling thread's MXCSR control/status register on x86_64.
    unsafe {
        core::arch::asm!("stmxcsr [{}]", in(reg) &mut csr, options(nostack, preserves_flags));
    }
    csr
}

#[inline]
pub fn enable_ftz_daz_current_thread() {
    #[cfg(target_arch = "x86_64")]
    {
        const MXCSR_FTZ_DAZ: u32 = 0x8040;
        let csr = read_mxcsr();
        if csr & MXCSR_FTZ_DAZ != MXCSR_FTZ_DAZ {
            let next = csr | MXCSR_FTZ_DAZ;
            // SAFETY: writes FTZ|DAZ bits into the calling thread's MXCSR on x86_64.
            unsafe {
                core::arch::asm!("ldmxcsr [{}]", in(reg) &next, options(nostack, preserves_flags));
            }
        }
    }
}

#[cfg(windows)]
struct DenormalsTrampolineCtx {
    start: unsafe extern "system" fn(*mut c_void) -> u32,
    param: *mut c_void,
}

#[cfg(windows)]
unsafe extern "system" fn denormals_thread_trampoline(ctx: *mut c_void) -> u32 {
    // SAFETY: `ctx` was created with `Box::into_raw` in `CreateThread` below.
    let boxed = unsafe { Box::from_raw(ctx.cast::<DenormalsTrampolineCtx>()) };
    enable_ftz_daz_current_thread();
    // SAFETY: invoking the title's own thread start routine and parameter.
    unsafe { (boxed.start)(boxed.param) }
}

/// Wraps title thread creation so that when `VICTORY_DENORMALS=1` / `@denormals=1`
/// is active (default OFF), each spawned title thread enables FTZ|DAZ
/// (`MXCSR |= 0x8040`) before running title code (ported from `larp-gtx-edition`,
/// GPL-3, commit `e97fe39`, `crates/larp-hle/src/modules/placement.rs`).
/// When OFF (default), forwards directly to Windows `CreateThread` with no trampoline.
pub extern "system" fn CreateThread(
    thread_attributes: *const c_void,
    stack_size: usize,
    start_address: Option<unsafe extern "system" fn(*mut c_void) -> u32>,
    parameter: *mut c_void,
    creation_flags: u32,
    thread_id: *mut u32,
) -> *mut c_void {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
        use windows_sys::Win32::System::Threading::CreateThread as HostCreateThread;
        if victory_gpu::denormals_on()
            && let Some(start) = start_address
        {
            static LOGGED: std::sync::Once = std::sync::Once::new();
            LOGGED.call_once(|| {
                tracing::info!("title threads enabling FTZ|DAZ (MXCSR |= 0x8040, VICTORY_DENORMALS=1)");
            });
            let ctx = Box::into_raw(Box::new(DenormalsTrampolineCtx { start, param: parameter }));
            // SAFETY: forwarding title's `CreateThread` arguments with our trampoline.
            let handle = unsafe {
                HostCreateThread(
                    thread_attributes.cast::<SECURITY_ATTRIBUTES>(),
                    stack_size,
                    Some(denormals_thread_trampoline),
                    ctx.cast(),
                    creation_flags,
                    thread_id,
                )
            };
            if handle.is_null() {
                // SAFETY: thread was never started; reclaim context box to avoid leak.
                unsafe { drop(Box::from_raw(ctx)) };
            }
            return handle;
        }
        // SAFETY: direct pass-through to host `CreateThread`.
        unsafe {
            HostCreateThread(
                thread_attributes.cast::<SECURITY_ATTRIBUTES>(),
                stack_size,
                start_address,
                parameter,
                creation_flags,
                thread_id,
            )
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (thread_attributes, stack_size, start_address, parameter, creation_flags, thread_id);
        std::ptr::null_mut()
    }
}

#[inline]
fn effective_disable_priority_boost(disable: i32, keep_boost: bool) -> i32 {
    if keep_boost && disable != 0 { 0 } else { disable }
}

/// Keeps Windows wake-up priority boost enabled when the title tries to disable
/// it (`disable_priority_boost != 0`) while `VICTORY_PRIORITY_BOOST=1` /
/// `@priority_boost=1` is active (default OFF; ported from `larp-gtx-edition`,
/// GPL-3, commit `e97fe39`, `crates/larp-hle/src/modules/placement.rs`).
pub extern "system" fn SetThreadPriorityBoost(thread: *mut c_void, disable_priority_boost: i32) -> i32 {
    #[cfg(windows)]
    {
        let keep_boost = victory_gpu::priority_boost_on();
        if keep_boost && disable_priority_boost != 0 {
            static LOGGED: std::sync::Once = std::sync::Once::new();
            LOGGED.call_once(|| {
                tracing::info!("keeping Windows thread priority boost enabled (VICTORY_PRIORITY_BOOST=1)");
            });
        }
        let disable = effective_disable_priority_boost(disable_priority_boost, keep_boost);
        // SAFETY: forwarding title's thread handle to host `SetThreadPriorityBoost`.
        unsafe { windows_sys::Win32::System::Threading::SetThreadPriorityBoost(thread, disable) }
    }
    #[cfg(not(windows))]
    {
        let _ = (thread, disable_priority_boost);
        1
    }
}

/// Process-wide counterpart to [`SetThreadPriorityBoost`] (`VICTORY_PRIORITY_BOOST=1`,
/// default OFF; ported from `larp-gtx-edition`, GPL-3, commit `e97fe39`).
pub extern "system" fn SetProcessPriorityBoost(process: *mut c_void, disable_priority_boost: i32) -> i32 {
    #[cfg(windows)]
    {
        mod host {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                pub fn SetProcessPriorityBoost(process: *mut std::ffi::c_void, disable: i32) -> i32;
            }
        }
        let keep_boost = victory_gpu::priority_boost_on();
        let disable = effective_disable_priority_boost(disable_priority_boost, keep_boost);
        // SAFETY: forwarding title's process handle to host `SetProcessPriorityBoost`.
        unsafe { host::SetProcessPriorityBoost(process, disable) }
    }
    #[cfg(not(windows))]
    {
        let _ = (process, disable_priority_boost);
        1
    }
}

/// `GROUP_AFFINITY`.
#[repr(C)]
pub struct GroupAffinity {
    mask: usize,
    group: u16,
    reserved: [u16; 3],
}

/// The title pins its threads as on the console: reported to the GPU side
/// (`victory_gpu::title_affinity`) for `VICTORY_PLACE_APART` / `VICTORY_PLACE_LANE`.
/// `VICTORY_TITLE_AFFINITY=0` leaves the title's threads unpinned.
pub extern "system" fn SetThreadGroupAffinity(
    thread: *mut c_void,
    affinity: *const GroupAffinity,
    previous: *mut GroupAffinity,
) -> i32 {
    mod host {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            pub fn SetThreadGroupAffinity(
                thread: *mut std::ffi::c_void,
                affinity: *const super::GroupAffinity,
                previous: *mut super::GroupAffinity,
            ) -> i32;
            pub fn GetThreadGroupAffinity(thread: *mut std::ffi::c_void, affinity: *mut super::GroupAffinity) -> i32;
        }
    }
    static FREE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let free = *FREE.get_or_init(|| std::env::var_os("VICTORY_TITLE_AFFINITY").is_some_and(|v| v == "0"));
    // SAFETY: the title passes its thread handle, requested affinity, and optional output pointer.
    unsafe {
        if let Some(asked) = affinity.as_ref() {
            #[cfg(windows)]
            victory_gpu::title_affinity(asked.mask, asked.group);
            tracing::debug!(mask = format_args!("{:#x}", asked.mask), group = asked.group, free, "the title pins a thread");
        }
        if free && !affinity.is_null() {
            return if previous.is_null() { 1 } else { host::GetThreadGroupAffinity(thread, previous) };
        }
        host::SetThreadGroupAffinity(thread, affinity, previous)
    }
}

/// Monotonic piecewise-linear virtual `QueryPerformanceCounter` clock used
/// only when `VICTORY_MAX_FRAME_DT_MS` / `@max_frame_dt=<ms>` is active.
///
/// Within `0..max_dt` of a frame, virtual time advances 1.0x real time (zero
/// slowdown at normal frame rates); past `max_dt` in a slow frame, virtual
/// time advances at 0.05x real time with remainder carry so spin-waits and
/// timeouts always terminate while boat/water physics never see giant `dt`.
struct VirtualQpc {
    inited: bool,
    last_real: i64,
    last_virt: i64,
    last_frame: u64,
    frame_full_used: i64,
    excess_rem: i64,
}

impl VirtualQpc {
    const fn new() -> Self {
        Self {
            inited: false,
            last_real: 0,
            last_virt: 0,
            last_frame: 0,
            frame_full_used: 0,
            excess_rem: 0,
        }
    }

    fn advance(&mut self, real: i64, freq: i64, frame: u64, max_ms: f32) -> i64 {
        if !self.inited {
            self.inited = true;
            self.last_real = real;
            self.last_virt = real;
            self.last_frame = frame;
            self.frame_full_used = 0;
            self.excess_rem = 0;
            return real;
        }
        let dr = real.saturating_sub(self.last_real).max(0);
        self.last_real = real;
        if frame != self.last_frame {
            self.last_frame = frame;
            self.frame_full_used = 0;
        }
        // Keep boot/loading (`frame == 0`) and live-disabled (`max_ms <= 0`) at 1:1
        // so the virtual clock stays strictly continuous with zero jump.
        if dr == 0 || frame == 0 || max_ms <= 0.0 || freq <= 0 {
            self.last_virt = self.last_virt.saturating_add(dr);
            return self.last_virt;
        }
        let max_ticks = ((f64::from(max_ms) * 0.001) * (freq as f64)).round().max(1.0) as i64;
        let rem = max_ticks.saturating_sub(self.frame_full_used).max(0);
        let full = dr.min(rem);
        let excess = dr - full;
        self.frame_full_used = self.frame_full_used.saturating_add(full);
        let slow = if excess > 0 {
            let num = self.excess_rem.saturating_add(excess);
            self.excess_rem = num % 20;
            num / 20
        } else {
            0
        };
        self.last_virt = self.last_virt.saturating_add(full).saturating_add(slow);
        self.last_virt
    }
}

static QPC_CLAMP_USED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static QPC_STATE: std::sync::Mutex<VirtualQpc> = std::sync::Mutex::new(VirtualQpc::new());

/// Overrides `QueryPerformanceCounter` when `@max_frame_dt` /
/// `VICTORY_MAX_FRAME_DT_MS` is active; passes straight through to the host
/// with zero overhead when never enabled.
pub extern "system" fn QueryPerformanceCounter(out: *mut i64) -> i32 {
    if out.is_null() {
        return 0;
    }
    let max_ms = victory_gpu::max_frame_dt_ms();
    if max_ms <= 0.0 && !QPC_CLAMP_USED.load(std::sync::atomic::Ordering::Relaxed) {
        return host::query_performance_counter(out);
    }
    if max_ms > 0.0 {
        QPC_CLAMP_USED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut real = 0i64;
    let ok = host::query_performance_counter(&mut real);
    if ok == 0 {
        return 0;
    }
    static FREQ: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    let freq = *FREQ.get_or_init(host::query_performance_frequency);
    let frame = victory_gpu::frames_begun();
    let virt = {
        let mut st = QPC_STATE.lock().unwrap_or_else(|e| e.into_inner());
        st.advance(real, freq, frame, max_ms)
    };
    // SAFETY: checked non-null; the title passes a writable LARGE_INTEGER pointer.
    unsafe { out.write(virt) };
    ok
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "kernel",
        dlls: &[
            "kernel32.dll",
            "kernelbase.dll",
            "api-ms-win-core-libraryloader-*",
            "api-ms-win-core-processthreads-*",
            "api-ms-win-core-processtopology-*",
            "api-ms-win-core-profile-*",
            "api-ms-win-core-debug-*",
            "api-ms-win-core-errorhandling-*",
            "api-ms-win-crt-runtime-*",
        ],
        exports: vec![
            hle_export!(__p___argc),
            hle_export!(__p___argv),
            hle_export!(GetModuleHandleW),
            hle_export!(GetModuleHandleA),
            hle_export!(GetModuleFileNameW),
            hle_export!(GetModuleFileNameA),
            hle_export!(LoadLibraryExA),
            hle_export!(LoadLibraryExW),
            hle_export!(LoadLibraryA),
            hle_export!(LoadLibraryW),
            hle_export!(GetProcAddress),
            hle_export!(FreeLibrary),
            hle_export!(DisableThreadLibraryCalls),
            hle_export!(OutputDebugStringA),
            hle_export!(OutputDebugStringW),
            hle_export!(exit),
            hle_export!(abort),
            hle_export!(terminate),
            hle_export!(_invalid_parameter_noinfo_noreturn),
            hle_export!(TerminateProcess),
            hle_export!(SetUnhandledExceptionFilter),
            hle_export!(SetThreadPriority),
            hle_export!(SetThreadPriorityBoost),
            hle_export!(SetProcessPriorityBoost),
            hle_export!(CreateThread),
            hle_export!(SetThreadGroupAffinity),
            hle_export!(QueryPerformanceCounter),
        ],
    }
}

/// The return addresses above the caller, as `module+rva`, for logs.
#[cfg(feature = "diagnostics")]
pub(crate) fn callers() -> String {
    host::callers()
}

#[cfg(windows)]
mod host {
    use std::ffi::c_void;

    use windows_sys::Win32::Foundation::{FreeLibrary, SetLastError};
    use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
    use windows_sys::Win32::System::LibraryLoader::{
        DisableThreadLibraryCalls, GetModuleFileNameA, GetModuleFileNameW, GetModuleHandleA,
        GetModuleHandleW, GetProcAddress, LoadLibraryExA, LoadLibraryExW,
    };
    use windows_sys::Win32::System::Threading::TerminateProcess;

    unsafe extern "C" {
        #[link_name = "exit"]
        fn crt_exit(code: i32) -> !;
        #[link_name = "abort"]
        fn crt_abort() -> !;
    }

    // SAFETY (every function): forwarding the title's own arguments to the
    // host API of the same name.

    pub(super) fn get_module_handle_w(name: *const u16) -> *mut c_void {
        // SAFETY: see above.
        unsafe { GetModuleHandleW(name) }
    }

    pub(super) fn get_module_handle_a(name: *const u8) -> *mut c_void {
        // SAFETY: see above.
        unsafe { GetModuleHandleA(name) }
    }

    pub(super) fn get_module_file_name_w(module: *mut c_void, out: *mut u16, size: u32) -> u32 {
        // SAFETY: see above.
        unsafe { GetModuleFileNameW(module, out, size) }
    }

    pub(super) fn get_module_file_name_a(module: *mut c_void, out: *mut u8, size: u32) -> u32 {
        // SAFETY: see above.
        unsafe { GetModuleFileNameA(module, out, size) }
    }

    pub(super) fn set_last_error(code: u32) {
        // SAFETY: see above.
        unsafe { SetLastError(code) }
    }

    pub(super) fn load_library_ex_a(name: *const u8, file: *mut c_void, flags: u32) -> *mut c_void {
        // SAFETY: see above.
        unsafe { LoadLibraryExA(name, file, flags) }
    }

    pub(super) fn load_library_ex_w(
        name: *const u16,
        file: *mut c_void,
        flags: u32,
    ) -> *mut c_void {
        // SAFETY: see above.
        unsafe { LoadLibraryExW(name, file, flags) }
    }

    pub(super) fn get_proc_address(module: *mut c_void, name: *const u8) -> *mut c_void {
        // SAFETY: see above.
        unsafe { GetProcAddress(module, name) }.map_or(std::ptr::null_mut(), |f| f as *mut c_void)
    }

    pub(super) fn free_library(module: *mut c_void) -> i32 {
        // SAFETY: see above.
        unsafe { FreeLibrary(module) }
    }

    pub(super) fn disable_thread_library_calls(module: *mut c_void) -> i32 {
        match victory_loader::disable_thread_calls(module as usize) {
            Some(done) => i32::from(done),
            // SAFETY: see above.
            None => unsafe { DisableThreadLibraryCalls(module) },
        }
    }

    pub(super) fn exit(code: i32) -> ! {
        // SAFETY: see above.
        unsafe { crt_exit(code) }
    }

    pub(super) fn abort() -> ! {
        // SAFETY: see above.
        unsafe { crt_abort() }
    }

    pub(super) fn terminate_process(process: *mut c_void, code: u32) -> i32 {
        // SAFETY: see above.
        unsafe { TerminateProcess(process, code) }
    }

    pub(super) fn query_performance_counter(out: *mut i64) -> i32 {
        // SAFETY: forwarding non-null output pointer to host `QueryPerformanceCounter`.
        unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(out) }
    }

    pub(super) fn query_performance_frequency() -> i64 {
        let mut freq = 0i64;
        // SAFETY: stack local output pointer.
        unsafe { windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut freq) };
        freq.max(1)
    }

    pub(super) fn set_unhandled_exception_filter(filter: extern "system" fn(*const c_void) -> i32) {
        // SAFETY: our filter takes the exception pointers as an opaque pointer.
        unsafe {
            windows_sys::Win32::System::Diagnostics::Debug::SetUnhandledExceptionFilter(
                std::mem::transmute::<
                    extern "system" fn(*const c_void) -> i32,
                    windows_sys::Win32::System::Diagnostics::Debug::LPTOP_LEVEL_EXCEPTION_FILTER,
                >(filter),
            )
        };
    }

    pub(super) fn report_unhandled(info: *const c_void) {
        // SAFETY: the system's exception pointers, passed to the filter.
        unsafe { victory_loader::report_unhandled(info.cast()) };
        victory_gpu::title_crashed();
    }

    pub(super) fn note_title_output(line: &str) {
        victory_loader::note_title_output(line);
    }

    /// Our caller's callers, as `module+rva`.
    pub(super) fn callers() -> String {
        let mut frames = [std::ptr::null_mut(); 12];
        // SAFETY: fills at most `frames.len()` return addresses.
        let n = unsafe {
            RtlCaptureStackBackTrace(
                2,
                frames.len() as u32,
                frames.as_mut_ptr(),
                std::ptr::null_mut(),
            )
        };
        let names: Vec<_> = frames[..usize::from(n)]
            .iter()
            .map(|&f| victory_loader::locate(f as usize))
            .collect();
        names.join(" < ")
    }
}

#[cfg(not(windows))]
mod host {
    use std::ffi::c_void;

    pub(super) fn get_module_handle_w(_: *const u16) -> *mut c_void {
        std::ptr::null_mut()
    }

    pub(super) fn get_module_handle_a(_: *const u8) -> *mut c_void {
        std::ptr::null_mut()
    }

    pub(super) fn load_library_ex_a(_: *const u8, _: *mut c_void, _: u32) -> *mut c_void {
        std::ptr::null_mut()
    }

    pub(super) fn get_module_file_name_w(_: *mut c_void, _: *mut u16, _: u32) -> u32 {
        0
    }

    pub(super) fn get_module_file_name_a(_: *mut c_void, _: *mut u8, _: u32) -> u32 {
        0
    }

    pub(super) fn set_last_error(_: u32) {}

    pub(super) fn load_library_ex_w(_: *const u16, _: *mut c_void, _: u32) -> *mut c_void {
        std::ptr::null_mut()
    }

    pub(super) fn get_proc_address(_: *mut c_void, _: *const u8) -> *mut c_void {
        std::ptr::null_mut()
    }

    pub(super) fn free_library(_: *mut c_void) -> i32 {
        0
    }

    pub(super) fn disable_thread_library_calls(_: *mut c_void) -> i32 {
        0
    }

    pub(super) fn exit(code: i32) -> ! {
        std::process::exit(code)
    }

    pub(super) fn abort() -> ! {
        std::process::abort()
    }

    pub(super) fn terminate_process(_: *mut c_void, code: u32) -> i32 {
        std::process::exit(code as i32)
    }

    pub(super) fn query_performance_counter(out: *mut i64) -> i32 {
        if !out.is_null() {
            // SAFETY: checked non-null.
            unsafe { out.write(0) };
        }
        1
    }

    pub(super) fn query_performance_frequency() -> i64 {
        10_000_000
    }

    pub(super) fn set_unhandled_exception_filter(_: extern "system" fn(*const c_void) -> i32) {}

    pub(super) fn report_unhandled(_: *const c_void) {}

    pub(super) fn note_title_output(_: &str) {}

    pub(super) fn callers() -> String {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The title's idle and lowest threads run below normal; the others as
    /// it sets them.
    #[test]
    fn no_title_thread_waits_for_idle_processors() {
        let given: Vec<i32> = [-15, -2, -1, 0, 1, 2, 15].into_iter().map(title_priority).collect();
        assert_eq!(given, [-1, -1, -1, 0, 1, 2, 15]);
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};
        std::thread::spawn(|| {
            // SAFETY: plain calls on this thread.
            let thread = unsafe { GetCurrentThread() };
            assert_eq!(SetThreadPriority(thread, -15), 1);
            // SAFETY: as above.
            assert_eq!(unsafe { GetThreadPriority(thread) }, -1);
        })
        .join()
        .unwrap();
    }

    #[test]
    fn only_the_highest_title_threads_are_lowered() {
        let given: Vec<i32> = [-15, -1, 0, 1, 2, 15].into_iter().map(|p| highest_at(p, -1)).collect();
        assert_eq!(given, [-15, -1, 0, 1, -1, 15]);
    }

    #[test]
    fn title_priority_max_caps_normal_through_highest_only() {
        let cap0: Vec<i32> = [-15, -1, 0, 1, 2, 15].into_iter().map(|p| cap_title_priority(p, 0)).collect();
        assert_eq!(cap0, [-15, -1, 0, 0, 0, 15]);
        let cap1: Vec<i32> = [-15, -1, 0, 1, 2, 15].into_iter().map(|p| cap_title_priority(p, 1)).collect();
        assert_eq!(cap1, [-15, -1, 0, 1, 1, 15]);
        let cap2: Vec<i32> = [-15, -1, 0, 1, 2, 15].into_iter().map(|p| cap_title_priority(p, 2)).collect();
        assert_eq!(cap2, [-15, -1, 0, 1, 2, 15]);
    }

    #[test]
    fn priority_boost_override_only_changes_disable_when_enabled() {
        assert_eq!(effective_disable_priority_boost(0, false), 0);
        assert_eq!(effective_disable_priority_boost(1, false), 1);
        assert_eq!(effective_disable_priority_boost(0, true), 0);
        assert_eq!(effective_disable_priority_boost(1, true), 0);
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn denormals_trampoline_sets_ftz_daz_on_spawned_thread_only() {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            CreateThread as HostCreateThread, INFINITE, WaitForSingleObject,
        };
        unsafe extern "system" fn read_csr(out: *mut c_void) -> u32 {
            let csr = read_mxcsr();
            // SAFETY: valid stack pointer owned by caller until join.
            unsafe { *out.cast::<u32>() = csr };
            0
        }
        let caller_before = read_mxcsr();
        let mut child_csr = 0u32;
        let ctx = Box::into_raw(Box::new(DenormalsTrampolineCtx {
            start: read_csr,
            param: (&raw mut child_csr).cast(),
        }));
        // SAFETY: spawning a short-lived thread with our trampoline and waiting for completion.
        let handle = unsafe {
            HostCreateThread(
                std::ptr::null(),
                0,
                Some(denormals_thread_trampoline),
                ctx.cast(),
                0,
                std::ptr::null_mut(),
            )
        };
        assert!(!handle.is_null());
        unsafe {
            WaitForSingleObject(handle, INFINITE);
            CloseHandle(handle);
        }
        let caller_after = read_mxcsr();
        assert_eq!(child_csr & 0x8040, 0x8040, "child thread must have FTZ|DAZ set");
        assert_eq!(caller_after, caller_before, "caller thread MXCSR must remain untouched");
    }

    #[test]
    fn title_images_report_their_original_path() {
        let base = 0x7000_0000_0000;
        runtime::set_image_path(base, std::path::Path::new(r"C:\title\game.exe"));
        let module = base as *mut c_void;
        let mut buf = [0xFFFFu16; 32];
        let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32);
        assert_eq!(
            String::from_utf16_lossy(&buf[..n as usize]),
            r"C:\title\game.exe"
        );
        assert_eq!(buf[n as usize], 0);

        // Too small: truncated, NUL-terminated, the buffer size returned.
        let mut small = [0u8; 4];
        assert_eq!(GetModuleFileNameA(module, small.as_mut_ptr(), 4), 4);
        assert_eq!(&small, &[b'C', b':', b'\\', 0]);
    }

    /// The title's arguments come right after the program, and the list ends
    /// in a null pointer; without any there is only the program.
    #[test]
    fn the_title_gets_its_own_arguments() {
        let read = |made: &TitleArgv| {
            // SAFETY: made above, kept for the whole run.
            unsafe {
                let (count, list) = (*made.count.get() as usize, *made.list.get());
                assert!((*list.add(count)).is_null());
                (0..count)
                    .map(|i| CStr::from_ptr(*list.add(i)).to_str().unwrap().to_owned())
                    .collect::<Vec<_>>()
            }
        };
        let some = title_argv("victory.exe", &["-skipToIIS".into(), "-x=1".into()]);
        assert_eq!(read(&some), ["victory.exe", "-skipToIIS", "-x=1"]);
        assert_eq!(read(&title_argv("victory.exe", &[])), ["victory.exe"]);
        // What the title is given: the same list every time.
        assert_eq!(__p___argc(), __p___argc());
        // SAFETY: as above.
        unsafe { assert_eq!((*__p___argc(), (**__p___argv()).is_null()), (1, false)) };
    }

    fn w(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    #[cfg(windows)]
    #[test]
    fn host_lookups_by_name_get_our_overrides() {
        let kernel32 = GetModuleHandleW(w("kernel32.dll").as_ptr());
        assert!(!kernel32.is_null());
        let ours = crate::registry::lookup("kernel32.dll", "CreateFileW").unwrap();
        assert_eq!(
            GetProcAddress(kernel32, c"CreateFileW".as_ptr().cast()) as usize,
            ours
        );
        // A plain name stays the host's.
        let host = host::get_proc_address(kernel32, c"GetTickCount".as_ptr().cast());
        assert!(!host.is_null());
        assert_eq!(
            GetProcAddress(kernel32, c"GetTickCount".as_ptr().cast()),
            host
        );
        // Host DLLs outside the host policy do not exist for the title.
        assert!(LoadLibraryW(w("wininet.dll").as_ptr()).is_null());
        assert!(LoadLibraryA(c"C:\\Windows\\System32\\urlmon".as_ptr().cast()).is_null());
        assert!(GetModuleHandleW(w("WININET.DLL").as_ptr()).is_null());
        assert_eq!(
            // SAFETY: reads this thread's last error.
            unsafe { windows_sys::Win32::Foundation::GetLastError() },
            ERROR_MOD_NOT_FOUND
        );
        assert!(!LoadLibraryW(w("kernel32").as_ptr()).is_null());
        // By ordinal too (ws2_32 #4 is `connect`).
        let ws2 = LoadLibraryW(w("ws2_32.dll").as_ptr());
        assert_eq!(
            GetProcAddress(ws2, 4 as *const u8) as usize,
            crate::registry::lookup("ws2_32.dll", "connect").unwrap()
        );
    }

    #[test]
    fn title_dlls_and_pseudo_modules_are_found_by_name() {
        let base = 0x7100_0000_0000usize;
        runtime::set_image_path(base, std::path::Path::new(r"C:\title\Mapped.dll"));
        runtime::set_title_dll_loader(Box::new(|file| match file {
            "late.dll" => Ok(Some(0x7200_0000_0000)),
            "broken.dll" => Err("bad image".into()),
            _ => Ok(None),
        }));
        let mapped = base as *mut c_void;
        assert_eq!(GetModuleHandleW(w("MAPPED").as_ptr()), mapped);
        assert_eq!(GetModuleHandleA(c"sub\\mapped.dll".as_ptr().cast()), mapped);
        assert_eq!(LoadLibraryW(w("mapped.dll").as_ptr()), mapped);
        assert_eq!(FreeLibrary(mapped), 1, "title images stay loaded");

        // Not mapped yet: `LoadLibrary` maps it, `GetModuleHandle` does not.
        assert!(GetModuleHandleW(w("late.dll").as_ptr()).is_null());
        assert_eq!(
            LoadLibraryA(c"late".as_ptr().cast()) as usize,
            0x7200_0000_0000
        );
        assert!(LoadLibraryA(c"broken.dll".as_ptr().cast()).is_null());
        // As data it runs no code, so the host loads it (and finds nothing).
        let data = LoadLibraryExW(w("late.dll").as_ptr(), std::ptr::null_mut(), 0x2);
        assert_ne!(data as usize, 0x7200_0000_0000);

        let runtime = LoadLibraryA(c"xgameruntime.dll".as_ptr().cast());
        assert!(!runtime.is_null());
        assert_eq!(GetModuleHandleW(w("XGameRuntime.dll").as_ptr()), runtime);
    }

    /// No buffer: nothing written, the error says it was too small.
    #[test]
    fn a_title_image_name_into_no_buffer() {
        let base = 0x7300_0000_0000;
        runtime::set_image_path(base, std::path::Path::new(r"C:\title\game.exe"));
        let module = base as *mut c_void;
        assert_eq!(GetModuleFileNameW(module, std::ptr::null_mut(), 0), 0);
        assert_eq!(GetModuleFileNameA(module, std::ptr::null_mut(), 0), 0);
        #[cfg(windows)]
        {
            // SAFETY: reads this thread's last error.
            let last = unsafe { windows_sys::Win32::Foundation::GetLastError() };
            assert_eq!(last, ERROR_INSUFFICIENT_BUFFER);
        }
    }

    #[test]
    fn virtual_qpc_is_monotonic_and_clamps_slow_frames() {
        const FREQ: i64 = 10_000_000; // 10 MHz -> 10,000 ticks/ms
        let ms = |n: i64| n * 10_000;
        let mut q = VirtualQpc::new();

        // Boot (`frame == 0`): 1:1 even over long stretches.
        assert_eq!(q.advance(ms(1000), FREQ, 0, 33.0), ms(1000));
        assert_eq!(q.advance(ms(1500), FREQ, 0, 33.0), ms(1500));

        // Normal 30+ fps (`frame == 1`, 20 ms <= 33 ms): zero slowdown.
        assert_eq!(q.advance(ms(1520), FREQ, 1, 33.0), ms(1520));

        // Slow frame (`frame == 2`, 150 ms with 33 ms cap): 33 ms + 0.05 * 117 ms = 38.85 ms.
        let v_before = q.advance(ms(1520), FREQ, 2, 33.0);
        let v_after = q.advance(ms(1670), FREQ, 2, 33.0);
        assert_eq!(v_after - v_before, ms(33) + (ms(117) / 20));

        // Tight spin-wait inside the same slow frame still advances monotonically at 0.05x.
        let mut prev = v_after;
        let mut real = ms(1670);
        for _ in 0..1000 {
            real += 100; // +10 us per poll -> 10 ms total
            let cur = q.advance(real, FREQ, 2, 33.0);
            assert!(cur >= prev);
            prev = cur;
        }
        assert!(prev > v_after, "spin-wait must still make forward progress");
        assert_eq!(prev - v_after, ms(10) / 20);

        // Live-toggled OFF (`max_ms == 0.0`): 1:1 continuous without jumping.
        let v_off = q.advance(real + ms(50), FREQ, 3, 0.0);
        assert_eq!(v_off - prev, ms(50));
    }
}
