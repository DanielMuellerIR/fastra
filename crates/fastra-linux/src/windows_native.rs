//! Win32-Zugriffe auf bereits geladene GTK-DLLs und native Fenster.
use gtk::{glib, prelude::*};
use std::ffi::{c_void, CStr};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
};

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub(crate) fn symbol(module: &str, name: &CStr) -> Option<unsafe extern "system" fn() -> isize> {
    let module = unsafe { GetModuleHandleW(wide(module).as_ptr()) };
    if module.is_null() {
        return None;
    }
    unsafe { GetProcAddress(module, name.as_ptr().cast()) }
}

pub(crate) fn hwnd(window: &impl IsA<gtk::Native>) -> Option<HWND> {
    let surface = window.surface()?;
    if !surface
        .type_()
        .is_a(glib::Type::from_name("GdkWin32Surface")?)
    {
        return None;
    }
    let address = symbol("libgtk-4-1.dll", c"gdk_win32_surface_get_handle")?;
    let handle: unsafe extern "C" fn(*mut c_void) -> HWND = unsafe { std::mem::transmute(address) };
    let hwnd = unsafe { handle(surface.as_ptr().cast()) };
    (!hwnd.is_null()).then_some(hwnd)
}

// Beim ersten Einblenden den wirklich ausgewählten Tab prüfen. Das Ereignis
// bleibt für den Test auch dann gesetzt, wenn der Launcher erst später endet.
pub(crate) fn observe_first_tab(ui: &std::rc::Rc<crate::Ui>) {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE},
    };
    let Some(expected) = std::env::var_os("FASTRA_WINDOWS_TEST_FIRST_TAB") else {
        return;
    };
    let Ok(suffix) = fastra_core::local_control::windows_pipe_test_suffix() else {
        return;
    };
    if suffix.is_empty() {
        return;
    }
    let owner = std::rc::Rc::downgrade(ui);
    thread_local! {
        static OBSERVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    ui.window.connect_map(move |_| {
        if OBSERVED.replace(true) {
            return;
        }
        let path = owner
            .upgrade()
            .and_then(|ui| ui.active())
            .and_then(|doc| doc.disk_path());
        if path.as_deref().and_then(std::path::Path::file_name) != Some(expected.as_os_str()) {
            return;
        }
        let name = wide(&format!(r"Local\FastraFirstTab{suffix}"));
        unsafe {
            let event = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
            if !event.is_null() {
                SetEvent(event);
                CloseHandle(event);
            }
        }
    });
}

pub(crate) fn attach_parent_console() {
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        System::Console::{AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_OUTPUT_HANDLE},
    };
    let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if stdout.is_null() || stdout == INVALID_HANDLE_VALUE {
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
}

pub(crate) fn current_user_sid() -> std::io::Result<String> {
    use std::{
        io,
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        ptr::null_mut,
    };
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::{
            Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenUser, TOKEN_QUERY,
            TOKEN_USER,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };

    let mut token = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    // TOKEN_USER enthält den Zeiger auf die SID. Der Puffer muss dafür
    // zeigergroß ausgerichtet sein und die SID selbst aufnehmen.
    let mut data = [0usize; 32];
    let mut length = 0;
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            data.as_mut_ptr().cast(),
            size_of_val(&data) as u32,
            &mut length,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let user = unsafe { &*data.as_ptr().cast::<TOKEN_USER>() };
    let mut sid = null_mut();
    if unsafe { ConvertSidToStringSidW(user.User.Sid, &mut sid) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let count = (0..256).find(|index| unsafe { *sid.add(*index) } == 0);
    let result = count
        .map(|count| String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(sid, count) }))
        .ok_or_else(|| io::Error::other("Invalid user SID"));
    unsafe { LocalFree(sid.cast()) };
    result
}

pub(crate) mod files;

pub(crate) fn system_dark() -> Option<bool> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let path = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value = wide("AppsUseLightTheme");
    let mut theme = 1u32;
    let mut length = 4;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            path.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut theme as *mut u32).cast(),
            &mut length,
        )
    };
    (result == 0 && length == 4).then_some(theme == 0)
}

pub(crate) fn title_theme(window: &gtk::Window, dark: bool) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
    if let Some(hwnd) = hwnd(window) {
        let dark = i32::from(dark);
        let result = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark as *const i32).cast(),
                size_of_val(&dark) as u32,
            )
        };
        if result < 0 {
            eprintln!("Fastra DwmSetWindowAttribute failed (HRESULT 0x{result:08X})");
        }
    }
}

pub(crate) fn worker_limits(bytes: usize, cpu_seconds: i64) -> bool {
    use windows_sys::Win32::{System::JobObjects::*, System::Threading::GetCurrentProcess};
    let mut belongs = 0;
    let current = unsafe { GetCurrentProcess() };
    if unsafe { IsProcessInJob(current, std::ptr::null_mut(), &mut belongs) } == 0 || belongs == 0 {
        return false;
    }
    // Der bestehende fastra-process-Job hält die Prozessgruppe und das
    // Zeitbudget. Der geschachtelte Job beschränkt den einzelnen Decoder.
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return false;
    }
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_PROCESS_TIME;
    limits.BasicLimitInformation.PerProcessUserTimeLimit = cpu_seconds * 10_000_000;
    limits.ProcessMemoryLimit = bytes;
    unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) != 0
            && AssignProcessToJobObject(job.as_raw_handle(), current) != 0
    }
}

pub(crate) fn init_dpi() {
    use windows_sys::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    // Ein Manifest oder Launcher kann den Kontext bereits gesetzt haben.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

fn input_selftest() -> bool {
    if !crate::source_panes::native_preflight_ready() {
        return false;
    }
    // Ein Signal allein genügt nicht. Der echte Eingabekontext muss ein
    // Veto vor dem Ersetzen der Auswahl beachten. Dasselbe gilt für Delete.
    let buffer = crate::source_panes::new_buffer(None);
    let view = sourceview5::View::with_buffer(&buffer);
    let controllers = view.observe_controllers();
    let Some(context) = (0..controllers.n_items()).find_map(|i| {
        controllers
            .item(i)?
            .downcast::<gtk::EventControllerKey>()
            .ok()?
            .im_context()
    }) else {
        return false;
    };
    buffer.set_text("aß");
    buffer.select_range(&buffer.start_iter(), &buffer.end_iter());
    let veto = view.connect_local("preflight-commit", false, |_| Some(true.to_value()));
    context.emit_by_name::<()>("commit", &[&"ö"]);
    view.disconnect(veto);
    if !buffer.has_selection()
        || buffer.text(&buffer.start_iter(), &buffer.end_iter(), true) != "aß"
    {
        return false;
    }
    context.emit_by_name::<()>("commit", &[&"ö"]);
    if buffer.text(&buffer.start_iter(), &buffer.end_iter(), true) != "ö" {
        return false;
    }
    let veto = buffer.connect_local("fastra-preflight-edits-v1", false, |_| {
        Some(true.to_value())
    });
    let delete =
        || buffer.delete_interactive(&mut buffer.start_iter(), &mut buffer.end_iter(), true);
    let blocked = !delete() && buffer.char_count() == 1;
    buffer.disconnect(veto);
    if !blocked || !delete() || buffer.char_count() != 0 {
        return false;
    }

    // Eine leere Benutzeraktion darf nach Undo den Redo-Schritt nicht löschen.
    let history = gtk::TextBuffer::new(None);
    history.set_enable_undo(true);
    history.insert_at_cursor("λ");
    history.undo();
    history.begin_user_action();
    history.end_user_action();
    if history.char_count() != 0 || !history.can_redo() {
        return false;
    }
    history.redo();
    history.char_count() == 1
}

pub(crate) fn selftest() -> i32 {
    init_dpi();
    if let Err(error) = gtk::init() {
        eprintln!("Fastra Windows selftest: {error}");
        return 2;
    }
    sourceview5::init();
    if sourceview5::LanguageManager::default()
        .language("rust")
        .is_none()
        || sourceview5::StyleSchemeManager::default()
            .scheme("Adwaita")
            .is_none()
    {
        eprintln!("Fastra Windows selftest: missing GtkSourceView language or style");
        return 2;
    }
    if !input_selftest() {
        eprintln!("Fastra Windows selftest: input preflight failed");
        return 2;
    }
    let Some(settings) = gtk::Settings::default() else {
        eprintln!("Fastra Windows selftest: no GTK settings");
        return 2;
    };
    let changed = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = changed.clone();
    let handler = settings.connect_notify_local(
        Some(crate::editor_options::appearance::COLOR_PROPERTY),
        move |_, _| observed.set(true),
    );
    for dark in [true, false] {
        crate::editor_options::appearance::set_preferred_dark(&settings, dark);
        if crate::editor_options::appearance::prefers_dark(&settings) != dark {
            eprintln!("Fastra Windows selftest: color scheme failed");
            return 2;
        }
    }
    settings.disconnect(handler);
    if !changed.get() {
        eprintln!("Fastra Windows selftest: no color scheme notification");
        return 2;
    }
    crate::fonts::register();
    if let Err(error) = crate::fonts::registration_status() {
        eprintln!("Fastra Windows selftest: {error}");
        crate::fonts::cleanup();
        return 2;
    }
    let window = gtk::Window::new();
    gtk::prelude::WidgetExt::realize(&window);
    let native = hwnd(&window).is_some();
    window.destroy();
    crate::fonts::cleanup();
    if !native {
        eprintln!("Fastra Windows selftest: no native GTK window handle");
        return 2;
    }
    println!("FASTRA_WINDOWS_NATIVE_SELFTEST_OK");
    0
}
