use super::{abi::*, Mode};
use gtk::{glib, prelude::*};
use std::{
    env,
    ffi::{c_void, OsStr},
    fs::{self, File, OpenOptions},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    ptr,
    rc::Rc,
    sync::OnceLock,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{FreeLibrary, HMODULE, HWND, RECT},
    Graphics::Gdi::ClientToScreen,
    System::{
        Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
        LibraryLoader::{
            GetModuleHandleW, GetProcAddress, LoadLibraryExW, LoadLibraryW,
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        },
    },
    UI::{
        HiDpi::GetDpiForWindow,
        Input::KeyboardAndMouse::{
            GetKeyState, GetKeyboardLayout, GetKeyboardState, MapVirtualKeyExW, ToUnicodeEx,
            MAPVK_VK_TO_VSC, VK_CONTROL, VK_MENU, VK_RMENU, VK_SHIFT,
        },
        WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, GetClientRect, GetParent, SetParent, SetWindowPos,
            ShowWindow, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_SHOWNA, WS_CHILD,
            WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_POPUP,
        },
    },
};

pub(super) const ARGUMENTS: &str = concat!(
    r#"--host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE fastra-preview.invalid , EXCLUDE fastra-rich.invalid" "#,
    "--proxy-server=http://127.0.0.1:9 ",
    "--disable-features=msSmartScreenProtection,msEdgeSmartScreen,EdgeSmartScreen,msEdgeAccountConsistency,",
    "OptimizationHints,MediaRouter,AutofillServerCommunication,Translate,msEdgeCollections,msEdgeSidebarV2 ",
    "--disable-background-networking --disable-component-update --disable-domain-reliability ",
    "--disable-sync --no-first-run --metrics-recording-only"
);

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(algorithm: Raw, buffer: *mut u8, len: u32, flags: u32) -> i32;
}
#[link(name = "shlwapi")]
unsafe extern "system" {
    pub(super) fn SHCreateMemStream(bytes: *const u8, length: u32) -> Raw;
}

pub(super) fn nonce() -> Result<String, Hr> {
    use std::fmt::Write as _;
    let mut random = [0; 32];
    check(unsafe { BCryptGenRandom(ptr::null_mut(), random.as_mut_ptr(), 32, 2) })?;
    let mut token = String::with_capacity(64);
    for byte in random {
        write!(token, "{byte:02x}").unwrap();
    }
    Ok(token)
}

type CreateEnvironment = unsafe extern "system" fn(*const u16, *const u16, Raw, Raw) -> Hr;
type BrowserVersion = unsafe extern "system" fn(*const u16, *mut *mut u16) -> Hr;
struct Library(HMODULE);
impl Drop for Library {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self.0) };
    }
}

pub(super) struct Loader {
    _library: Library,
    create: CreateEnvironment,
    browser_version: BrowserVersion,
}
impl Loader {
    fn open() -> Result<Self, Hr> {
        let name = "WebView2Loader.dll";
        let local = env::current_exe().ok().map(|exe| exe.with_file_name(name));
        let mut module = local.map_or(ptr::null_mut(), |path| unsafe {
            LoadLibraryW(wide(path).as_ptr())
        });
        if module.is_null() {
            module = unsafe {
                LoadLibraryExW(
                    wide(name).as_ptr(),
                    ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            };
        }
        if module.is_null() {
            return Err(0x8007007e_u32 as Hr);
        }
        let library = Library(module);
        let create = unsafe {
            GetProcAddress(
                module,
                c"CreateCoreWebView2EnvironmentWithOptions".as_ptr().cast(),
            )
        }
        .ok_or(FAIL)?;
        let version = unsafe {
            GetProcAddress(
                module,
                c"GetAvailableCoreWebView2BrowserVersionString"
                    .as_ptr()
                    .cast(),
            )
        }
        .ok_or(FAIL)?;
        Ok(Self {
            _library: library,
            create: unsafe { std::mem::transmute::<_, CreateEnvironment>(create) },
            browser_version: unsafe { std::mem::transmute::<_, BrowserVersion>(version) },
        })
    }

    pub(super) fn initialize(profile: &Path, german: bool, result: Com) -> Result<(), Hr> {
        if startup_overridden() {
            return Err(OVERRIDDEN);
        }
        APARTMENT.with(|apartment| apartment.as_ref().map(|_| ()).map_err(|hr| *hr))?;
        let loader = LOADER.with(|slot| -> Result<Rc<Loader>, Hr> {
            if let Some(loader) = slot.borrow().as_ref() {
                return Ok(loader.clone());
            }
            let loader = Rc::new(Self::open()?);
            *slot.borrow_mut() = Some(loader.clone());
            Ok(loader)
        })?;
        let available = take_wide(1024, |out| {
            check(unsafe { (loader.browser_version)(ptr::null(), out) })
        })?;
        // WebView2Loader lehnt eine leere TargetCompatibleBrowserVersion mit E_INVALIDARG (0x80070057) ab.
        let target_version = available
            .split_whitespace()
            .next()
            .filter(|v| v.split('.').count() == 4 && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
            .unwrap_or("120.0.2210.55");
        let options = options(ARGUMENTS, german, target_version);
        check(unsafe {
            (loader.create)(
                ptr::null(),
                wide(profile).as_ptr(),
                options.raw(),
                result.raw(),
            )
        })
    }
}

pub(super) const OVERRIDDEN: Hr = 0x8004fa01_u32 as Hr;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        key: Raw,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        value_type: *mut u32,
        data: Raw,
        size: *mut u32,
    ) -> i32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn GetCurrentProcessExplicitAppUserModelID(id: *mut *mut u16) -> Hr;
}

fn startup_overridden() -> bool {
    if [
        "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER",
        "WEBVIEW2_USER_DATA_FOLDER",
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "WEBVIEW2_PIPE_FOR_SCRIPT_DEBUGGER",
        "WEBVIEW2_WAIT_FOR_SCRIPT_DEBUGGER",
    ]
    .iter()
    .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        return true;
    }

    // Microsoft erlaubt es, Pfad und Argumente per Richtlinie zu übersteuern.
    // Betroffene Fastra-Instanzen bleiben geschlossen, bevor Edge startet.
    let mut names = vec![wide("*")];
    if let Ok(exe) = env::current_exe() {
        if let Some(name) = exe.file_name() {
            names.push(wide(name));
        }
    }
    if let Ok(id) = take_wide(1024, |out| {
        check(unsafe { GetCurrentProcessExplicitAppUserModelID(out) })
    }) {
        names.push(wide(id));
    }
    for property in [
        "BrowserExecutableFolder",
        "UserDataFolder",
        "AdditionalBrowserArguments",
    ] {
        let subkey = wide(format!(
            r"Software\Policies\Microsoft\Edge\WebView2\{property}"
        ));
        for root in [0x80000001_u32, 0x80000002_u32] {
            let key = root as i32 as isize as Raw; // HKEY_CURRENT_USER / HKEY_LOCAL_MACHINE
            for name in &names {
                let mut size = 0;
                let status = unsafe {
                    RegGetValueW(
                        key,
                        subkey.as_ptr(),
                        name.as_ptr(),
                        0xffff,
                        ptr::null_mut(),
                        ptr::null_mut(),
                        &mut size,
                    )
                };
                if !matches!(status, 2 | 3) {
                    // ERROR_FILE_NOT_FOUND / ERROR_PATH_NOT_FOUND
                    return true;
                }
            }
        }
    }
    false
}

struct Apartment;
impl Apartment {
    fn enter() -> Result<Self, Hr> {
        check(unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) })?;
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

thread_local! {
    static APARTMENT: Result<Apartment, Hr> = Apartment::enter();
    static LOADER: std::cell::RefCell<Option<Rc<Loader>>> = const { std::cell::RefCell::new(None) };
    static PARKING: Option<Window> = Window::create(ptr::null_mut(), WS_POPUP).ok();
}

pub(super) fn local_root() -> std::io::Result<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("Fastra"))
        .ok_or_else(|| std::io::Error::other("LOCALAPPDATA"))
}

struct Profile {
    // Der exklusive Handle schützt auch bei gleichzeitig laufenden Fastra-Instanzen.
    _lock: File,
    dir: tempfile::TempDir,
}

fn profile_lock(path: &Path, create: bool) -> std::io::Result<File> {
    // OPEN_REPARSE_POINT verhindert, dass die Lock-Datei per Link umgeleitet wird.
    OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(create)
        .share_mode(0)
        .custom_flags(0x00200000)
        .open(path.join("fastra.lock"))
}

fn profile_directory(mode: Mode) -> std::io::Result<Profile> {
    let name = match mode {
        Mode::Preview => "preview",
        Mode::Rich => "rich",
    };
    let root = local_root()?.join("WebView2").join(name);
    fs::create_dir_all(&root)?;
    if let Ok(entries) = fs::read_dir(&root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(info) = fs::symlink_metadata(&path) else {
                continue;
            };
            if entry.file_name().to_str().is_some_and(|name| name.starts_with("session-"))
                && info.is_dir()
                && info.file_attributes() & 0x400 == 0 // FILE_ATTRIBUTE_REPARSE_POINT
                && info.modified().ok().and_then(|time| time.elapsed().ok())
                    .is_some_and(|age| age > Duration::from_secs(86_400))
            {
                if let Ok(lock) = profile_lock(&path, false) {
                    // Umbenennen würde das Verzeichnis nach einem Abbruch
                    // verwaisen lassen. WebView2-Handles sperren aktive Dateien.
                    drop(lock);
                    let _ = fs::remove_dir_all(path);
                }
            }
        }
    }
    let dir = tempfile::Builder::new()
        .prefix("session-")
        .tempdir_in(root)?;
    let lock = profile_lock(dir.path(), true)?;
    Ok(Profile { _lock: lock, dir })
}

pub(super) fn profile(mode: Mode) -> Result<PathBuf, Hr> {
    static PREVIEW: OnceLock<Profile> = OnceLock::new();
    static RICH: OnceLock<Profile> = OnceLock::new();
    let slot = match mode {
        Mode::Preview => &PREVIEW,
        Mode::Rich => &RICH,
    };
    if let Some(profile) = slot.get() {
        return Ok(profile.dir.path().to_path_buf());
    }
    let candidate = profile_directory(mode).map_err(|_| 0x80070005_u32 as Hr)?;
    let _ = slot.set(candidate);
    Ok(slot.get().unwrap().dir.path().to_path_buf())
}

struct Window(HWND);
impl Window {
    fn create(parent: HWND, style: u32) -> Result<Self, Hr> {
        let window = unsafe {
            CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                ptr::null(),
                style,
                0,
                0,
                0,
                0,
                parent,
                ptr::null_mut(),
                GetModuleHandleW(ptr::null()),
                ptr::null(),
            )
        };
        if window.is_null() {
            Err(FAIL)
        } else {
            Ok(Self(window))
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

pub(super) struct Host(Window);
impl Host {
    pub(super) fn new(parent: HWND) -> Result<Self, Hr> {
        Window::create(parent, WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS).map(Self)
    }
    pub(super) fn hwnd(&self) -> HWND {
        self.0 .0
    }
    pub(super) fn parent(&self) -> HWND {
        unsafe { GetParent(self.hwnd()) }
    }
    pub(super) fn park(&self) {
        self.show(false);
        PARKING.with(|parking| {
            if let Some(parking) = parking {
                unsafe { SetParent(self.hwnd(), parking.0) };
            }
        });
    }
    pub(super) fn place(&self, parent: HWND, bounds: RECT) -> bool {
        unsafe {
            let hwnd = self.hwnd();
            if self.parent() != parent && SetParent(hwnd, parent).is_null() {
                return false;
            }
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                bounds.left,
                bounds.top,
                bounds.right - bounds.left,
                bounds.bottom - bounds.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            ) != 0
        }
    }
    pub(super) fn client_bounds(&self) -> Option<RECT> {
        let mut bounds = RECT::default();
        (unsafe { GetClientRect(self.hwnd(), &mut bounds) } != 0).then_some(bounds)
    }

    pub(super) fn show(&self, visible: bool) {
        unsafe { ShowWindow(self.hwnd(), if visible { SW_SHOWNA } else { SW_HIDE }) };
    }
}

pub(super) struct Geometry {
    pub hwnd: HWND,
    pub bounds: RECT,
    pub dpi: u32,
    pub screen_origin: (i32, i32),
}
pub(super) fn surface_handle(surface: &gtk::gdk::Surface) -> Option<HWND> {
    let module = unsafe { GetModuleHandleW(wide(OsStr::new("libgtk-4-1.dll")).as_ptr()) };
    if module.is_null() {
        return None;
    }
    let function =
        unsafe { GetProcAddress(module, c"gdk_win32_surface_get_handle".as_ptr().cast()) }?;
    let handle: unsafe extern "C" fn(*mut c_void) -> HWND =
        unsafe { std::mem::transmute(function) };
    let hwnd = unsafe { handle(surface.as_ptr().cast()) };
    (!hwnd.is_null()).then_some(hwnd)
}

pub(super) fn geometry(widget: &gtk::DrawingArea) -> Option<Geometry> {
    let native = widget.native()?;
    let surface = native.surface()?;
    let hwnd = surface_handle(&surface)?;
    let native_widget = native.clone().dynamic_cast::<gtk::Widget>().ok()?;
    let bounds = widget.compute_bounds(&native_widget)?;
    let mut client = RECT::default();
    let mut origin = windows_sys::Win32::Foundation::POINT::default();
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if unsafe { GetClientRect(hwnd, &mut client) } == 0
        || unsafe { ClientToScreen(hwnd, &mut origin) } == 0
        || dpi == 0
        || surface.width() <= 0
        || surface.height() <= 0
    {
        return None;
    }
    // GTK-Koordinaten auf die echten Clientpixel abbilden. Die äußeren
    // Kanten bleiben auch bei fraktioneller DPI und GTK-Rundung deckungsgleich.
    let sx = f64::from(client.right - client.left) / f64::from(surface.width());
    let sy = f64::from(client.bottom - client.top) / f64::from(surface.height());
    let px =
        |value: f32, origin: f64, scale: f64| ((f64::from(value) - origin) * scale).round() as i32;
    let (x, y) = native.surface_transform();
    Some(Geometry {
        hwnd,
        bounds: RECT {
            left: px(bounds.x(), x, sx),
            top: px(bounds.y(), y, sy),
            right: px(bounds.x() + bounds.width(), x, sx),
            bottom: px(bounds.y() + bounds.height(), y, sy),
        },
        dpi,
        screen_origin: (origin.x, origin.y),
    })
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnableWindow(window: HWND, enable: i32) -> i32;
    fn GetFocus() -> HWND;
    fn SetFocus(window: HWND) -> HWND;
    fn IsChild(parent: HWND, child: HWND) -> i32;
}

impl Host {
    pub(super) fn set_sensitive(&self, sensitive: bool) {
        unsafe { EnableWindow(self.hwnd(), i32::from(sensitive)) };
    }

    pub(super) fn has_focus(&self) -> bool {
        unsafe {
            let focus = GetFocus();
            focus == self.hwnd() || IsChild(self.hwnd(), focus) != 0
        }
    }

    pub(super) fn release_focus(&self) {
        if self.has_focus() {
            unsafe { SetFocus(self.parent()) };
        }
    }
}

fn altgr_text(key: u32) -> bool {
    let mut state = [0; 256];
    let mut text = [0; 8];
    unsafe {
        if GetKeyboardState(state.as_mut_ptr()) == 0 {
            return true;
        }
        let layout = GetKeyboardLayout(0);
        let scan = MapVirtualKeyExW(key, MAPVK_VK_TO_VSC, layout);
        // Flag 4 lässt den Zustand von Tottasten bei dieser Abfrage unverändert.
        let count = ToUnicodeEx(
            key,
            scan,
            state.as_ptr(),
            text.as_mut_ptr(),
            text.len() as i32,
            4,
            layout,
        );
        count < 0
            || (count > 0
                && char::decode_utf16(text.into_iter().take(count as usize))
                    .any(|value| value.is_ok_and(|ch| !ch.is_control())))
    }
}

pub(super) fn accelerator(key: u32) -> Option<String> {
    let pressed = |key| unsafe { GetKeyState(i32::from(key)) < 0 };
    let ctrl = pressed(VK_CONTROL);
    let shift = pressed(VK_SHIFT);
    let alt = pressed(VK_MENU);
    if pressed(VK_RMENU) || (alt && ctrl && altgr_text(key)) {
        // Auch linkes Strg+Alt kann das dritte Zeichen der Tastenbelegung eingeben.
        return None;
    }
    let key = match key {
        0x41..=0x5a | 0x30..=0x39 if ctrl || alt => {
            char::from_u32(key)?.to_ascii_lowercase().to_string()
        }
        0x70..=0x87 => format!("F{}", key - 0x6f),
        0x1b => "Escape".into(),
        0x09 if ctrl => "Tab".into(),
        0x0d if ctrl => "Return".into(),
        0xbc if ctrl => "comma".into(),
        0x6b if ctrl => "KP_Add".into(),
        0x6d if ctrl => "KP_Subtract".into(),
        0xbb if ctrl => if shift { "plus" } else { "equal" }.into(),
        0xbd if ctrl => "minus".into(),
        _ => return None,
    };
    Some(format!(
        "{}{}{}{key}",
        if ctrl { "<Control>" } else { "" },
        if alt { "<Alt>" } else { "" },
        if shift { "<Shift>" } else { "" },
    ))
}
