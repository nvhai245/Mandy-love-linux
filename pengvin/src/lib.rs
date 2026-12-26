//! Mandy Love on PengVIn (Linux): the Windows build's mod (`source/`), loaded by PengVIn as a native
//! mod and registered with VISE (`libvise.so`) as one of its plugins, through PengVIn's VISE bridge.
//!
//! What it does is the Windows build's own code: `wears`, `settings`, `look_items`, `zrox` and
//! `roster` are the same files. What differs is how it gets in:
//! - PengVIn gives the game's place (`title_base`), so nothing is searched;
//! - the hooks are written before the game starts (`hook`, PengVIn's `stage_patch`), or, if the
//!   game's code is not there yet, once it is (`patch_live`);
//! - memory is read through PengVIn's guarded reads (`mem`);
//! - the naked key is a PengVIn hotkey (`=` unless rebound in Pause, Settings, PengVIn, Mods);
//! - `protagonist-swap.ini` and `protagonist-swap.log` are in the mod's data folder,
//!   `<mods>/.pengvin/data/mandy-love/`, read again every second as on Windows.

#![allow(non_snake_case, static_mut_refs, clippy::missing_safety_doc)]

mod hook;
#[path = "../../source/src/look_items.rs"]
mod look_items;
mod mem;
#[path = "../../source/src/roster.rs"]
mod roster;
#[path = "../../source/src/settings.rs"]
mod settings;
#[path = "../../source/src/wears.rs"]
mod wears;
#[path = "../../source/src/zrox.rs"]
mod zrox;

use std::ffi::c_void;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use vise_bridge::pengvin_mod::actions::{ActionId, KeyChord};
use vise_bridge::pengvin_mod::input::VK_OEM_PLUS;
use vise_bridge::pengvin_mod::{declare_mod, Host, LogLevel, NativeMod};
use vise_bridge::ViseBridgeMod;

const VERSION: &str = "alpha 2.0 (Mandy-only build: Mandy in place of Lucia, no menu), PengVIn build";

/// The game this is for: game_scarlett_master.exe of the Xbox version 1.0.2.1, by its PE header.
const GAME_TIMESTAMP: u32 = 0x6AF7_83D4;
const GAME_SIZE_OF_IMAGE: u32 = 0x0B06_D000;

/// A path in the mod's data folder: `settings` and `log` put their files beside it.
pub(crate) static SELF_PATH: OnceLock<PathBuf> = OnceLock::new();
static HOST: OnceLock<Host> = OnceLock::new();

pub(crate) fn host() -> Option<Host> {
    HOST.get().copied()
}

/// Set by the naked hotkey (on the game's script thread), taken by the every-frame hook.
static NAKED_PRESSED: AtomicBool = AtomicBool::new(false);

/// Whether the naked key has been pressed since the last call (once per press).
pub(crate) fn naked_pressed() -> bool {
    NAKED_PRESSED.swap(false, Relaxed)
}

unsafe extern "C" fn naked_action(_user: usize, _id: ActionId) {
    NAKED_PRESSED.store(true, Relaxed);
}

/// One line at a time: the game's threads and the script thread both write.
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn log(line: &str) {
    let Some(path) = SELF_PATH.get() else { return };
    let file = path.with_file_name("protagonist-swap.log");
    let _held = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(f, "{}  {line}", local_time());
    }
}

/// The local time as the Windows build writes it.
fn local_time() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as libc::time_t;
    // SAFETY: plain libc; `tm` is ours.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&secs, &mut tm) };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        now.subsec_millis()
    )
}

/// Says a line in our log and in PengVIn's log of this mod.
fn tell(level: LogLevel, line: &str) {
    log(line);
    if let Some(h) = host() {
        h.log(level, line);
    }
}

// VISE's plugin entry (VISE C ABI, sdk/include/vise.h): VISE calls it once it has our
// registration. The mod needs nothing from VISE; this tells VISE who it is.
#[repr(C)]
struct ViseStrView {
    data: *const u8,
    len: usize,
}

#[repr(C)]
struct VisePluginInfo {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    name: ViseStrView,
    version: ViseStrView,
    author: ViseStrView,
}

unsafe extern "C" fn vise_plugin_init(_host: *const c_void, info: *mut c_void) -> i32 {
    let info = info.cast::<VisePluginInfo>();
    if info.is_null() {
        return 1; // VISE_ERR_INVALID_ARG
    }
    let view = |s: &'static str| ViseStrView { data: s.as_ptr(), len: s.len() };
    // SAFETY: VISE hands over a vise_plugin_info_v1 of its own to fill.
    unsafe {
        *info = VisePluginInfo {
            size: std::mem::size_of::<VisePluginInfo>() as u32,
            abi_major: 1,
            abi_minor: 1,
            name: view("mandy-love"),
            version: view(VERSION),
            author: view("Cosatal, from Sweet-Victory's Protagonist Swap Mod"),
        };
    }
    log("loaded by VISE as a plugin");
    0 // VISE_OK
}

unsafe extern "C" fn vise_plugin_shutdown(_host: *const c_void) {}

/// Whether the hooks are in; when not, the script thread tries again (`MandyLove::tick`).
static INSTALLED: AtomicBool = AtomicBool::new(false);
static GAVE_UP: AtomicBool = AtomicBool::new(false);

struct MandyLove {
    vise: ViseBridgeMod,
    /// Seconds since the settings file was last read.
    since_read: Mutex<f64>,
    /// Seconds waited for the game's code, and seconds it has looked as this build has it.
    waited: Mutex<(f64, f64)>,
}

impl NativeMod for MandyLove {
    fn init(host: Host) -> Result<Self, String> {
        let _ = HOST.set(host);
        let data = PathBuf::from(host.data_dir());
        if !data.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(&data);
            let _ = SELF_PATH.set(data.join("mandy-love"));
        }
        if let Some(path) = SELF_PATH.get() {
            let file = path.with_file_name("protagonist-swap.log");
            if std::fs::metadata(&file).is_ok_and(|m| m.len() > 4 * 1024 * 1024) {
                let _ = std::fs::remove_file(&file);
            }
        }
        tell(LogLevel::Info, &format!("Protagonist Swap {VERSION} loaded by PengVIn (pid {})", std::process::id()));
        if host.title_timestamp() != GAME_TIMESTAMP || host.title_image_size() != GAME_SIZE_OF_IMAGE {
            let why = format!(
                "this game is not game_scarlett_master.exe 1.0.2.1 (timestamp {:#x}, size {:#x}): the mod stays off",
                host.title_timestamp(),
                host.title_image_size()
            );
            tell(LogLevel::Error, &why);
            return Err(why);
        }
        tell(LogLevel::Info, &format!("game found at 0x{:X} (game_scarlett_master.exe 1.0.2.1)", host.title_base()));
        let vise = ViseBridgeMod::build(host, "mandy-love", Some(vise_plugin_init), Some(vise_plugin_shutdown), None, None);
        Ok(Self { vise, since_read: Mutex::new(0.0), waited: Mutex::new((0.0, 0.0)) })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        self.vise.register_bridge();
        let naked = host
            .actions()
            .action("naked", "Naked")
            .description("Takes Mandy's clothes off, and puts her outfit back on.")
            .default_key(KeyChord::key(VK_OEM_PLUS))
            .on_trigger(naked_action, 0);
        if naked.is_none() {
            tell(LogLevel::Warn, "the naked hotkey could not be registered");
        }
        if let Some(line) = settings::reload() {
            log(&line);
        }
        // Before the game starts, as Darner does: its code is mapped, none of it runs yet.
        let base = host.title_base();
        if wears::code_ready(base) {
            hook::set_preboot(true);
            let placed = wears::install(base);
            hook::set_preboot(false);
            match placed {
                Ok(()) => INSTALLED.store(true, Relaxed),
                Err(e) => {
                    GAVE_UP.store(true, Relaxed);
                    tell(LogLevel::Error, &format!("the hooks were NOT placed, the mod stays off: {e}"));
                }
            }
        } else {
            log("the game's code is not ready yet: the hooks are placed once it is");
        }
        Ok(())
    }

    fn tick(&self, _frame: u32, dt: f64, _player_ready: bool) {
        // The hooks, if they could not go in before the start: once the code at every hook's
        // place has been as this build has it for 3 s (as on Windows), for up to five minutes.
        if !INSTALLED.load(Relaxed) && !GAVE_UP.load(Relaxed) {
            let base = host().map_or(0, |h| h.title_base());
            let mut waited = self.waited.lock().unwrap_or_else(|e| e.into_inner());
            let (total, steady) = &mut *waited;
            *total += dt;
            *steady = if wears::code_ready(base) { *steady + dt } else { 0.0 };
            if *steady >= 3.0 {
                match wears::install(base) {
                    Ok(()) => INSTALLED.store(true, Relaxed),
                    Err(e) => {
                        GAVE_UP.store(true, Relaxed);
                        tell(LogLevel::Error, &format!("the hooks were NOT placed, the mod stays off: {e}"));
                    }
                }
            } else if *total > 300.0 && !GAVE_UP.swap(true, Relaxed) {
                tell(LogLevel::Error, "the game's code never looked as this build has it: the mod stays off");
            }
        }
        // The settings file, read again every second.
        let mut since = self.since_read.lock().unwrap_or_else(|e| e.into_inner());
        *since += dt;
        if *since >= 1.0 {
            *since = 0.0;
            if let Some(line) = settings::reload() {
                log(&line);
            }
        }
    }

    fn shutdown(&self) {
        self.vise.shutdown_bridge();
        log("PengVIn is closing: the mod stops");
    }
}

declare_mod!(MandyLove);
