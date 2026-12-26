//! Verwendete Ausschnitte der WebView2-Win32-ABI. Ausgelassene Slots bleiben
//! zeigergroß; Erweiterungen werden immer über QueryInterface abgefragt.
use std::{
    ffi::{c_void, OsStr},
    marker::PhantomData,
    os::windows::ffi::OsStrExt,
    panic::{catch_unwind, AssertUnwindSafe},
    ptr::{self, NonNull},
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};
use windows_sys::{
    core::GUID,
    Win32::{
        Foundation::{HWND, RECT},
        System::Com::{CoTaskMemAlloc, CoTaskMemFree},
    },
};

pub(super) type Raw = *mut c_void;
pub(super) type Hr = i32;
pub(super) const FAIL: Hr = 0x80004005_u32 as i32;
const NO_INTERFACE: Hr = 0x80004002_u32 as i32;
const POINTER: Hr = 0x80004003_u32 as i32;
const NOT_IMPLEMENTED: Hr = 0x80004001_u32 as i32;
const UNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);

pub(super) fn check(hr: Hr) -> Result<(), Hr> {
    if hr < 0 {
        Err(hr)
    } else {
        Ok(())
    }
}

type Query = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> Hr;
type RefCount = unsafe extern "system" fn(Raw) -> u32;
#[repr(C)]
struct Unknown {
    query: Query,
    add_ref: RefCount,
    release: RefCount,
}

pub(super) unsafe fn vtable<T>(raw: Raw) -> &'static T {
    unsafe { &**raw.cast::<*const T>() }
}

// Jeder Aufruf bezeichnet die konkrete Schnittstelle und den Slot aus dem SDK.
macro_rules! call {
    ($raw:expr, $interface:ty, $slot:ident $(, $arg:expr)* $(,)?) => {{
        let raw: $crate::web::webview2::abi::Raw = $raw;
        let function = unsafe { $crate::web::webview2::abi::vtable::<$interface>(raw).$slot };
        $crate::web::webview2::abi::check(unsafe { function(raw $(, $arg)*) })
    }};
}
pub(super) use call;

pub(super) struct Com(NonNull<c_void>, PhantomData<Rc<()>>);
impl Com {
    pub(super) unsafe fn from_owned(raw: Raw) -> Result<Self, Hr> {
        NonNull::new(raw)
            .map(|p| Self(p, PhantomData))
            .ok_or(POINTER)
    }

    pub(super) unsafe fn retain(raw: Raw) -> Result<Self, Hr> {
        let value = unsafe { Self::from_owned(raw)? };
        unsafe { (vtable::<Unknown>(raw).add_ref)(raw) };
        Ok(value)
    }

    pub(super) fn raw(&self) -> Raw {
        self.0.as_ptr()
    }

    pub(super) fn query(&self, iid: &GUID) -> Result<Self, Hr> {
        out(|out| call!(self.raw(), Unknown, query, iid, out))
    }
}
impl Clone for Com {
    fn clone(&self) -> Self {
        unsafe { (vtable::<Unknown>(self.raw()).add_ref)(self.raw()) };
        Self(self.0, PhantomData)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { (vtable::<Unknown>(self.raw()).release)(self.raw()) };
    }
}

pub(super) fn out(call: impl FnOnce(*mut Raw) -> Result<(), Hr>) -> Result<Com, Hr> {
    let mut raw = ptr::null_mut();
    let result = call(&mut raw);
    let value = unsafe { Com::from_owned(raw) };
    result.and(value)
}

pub(super) fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain([0]).collect()
}

pub(super) fn take_wide(
    limit: usize,
    call: impl FnOnce(*mut *mut u16) -> Result<(), Hr>,
) -> Result<String, Hr> {
    let mut raw = ptr::null_mut();
    let result = call(&mut raw);
    let value = result.and_then(|()| {
        if raw.is_null() {
            Err(POINTER)
        } else {
            unsafe { read_wide(raw, limit) }
        }
    });
    unsafe { CoTaskMemFree(raw.cast()) };
    value
}

unsafe fn read_wide(raw: *const u16, limit: usize) -> Result<String, Hr> {
    for len in 0..=limit {
        if unsafe { raw.add(len).read() } == 0 {
            let units = unsafe { std::slice::from_raw_parts(raw, len) };
            return String::from_utf16(units).map_err(|_| FAIL);
        }
    }
    Err(FAIL)
}

pub(super) type AddEvent = unsafe extern "system" fn(Raw, Raw, *mut i64) -> Hr;
pub(super) type RemoveEvent = unsafe extern "system" fn(Raw, i64) -> Hr;
type Bool = unsafe extern "system" fn(Raw, i32) -> Hr;
type Scalar = unsafe extern "system" fn(Raw, f64) -> Hr;
type StringGet = unsafe extern "system" fn(Raw, *mut *mut u16) -> Hr;
type StringSet = unsafe extern "system" fn(Raw, *const u16) -> Hr;
type GetI32 = unsafe extern "system" fn(Raw, *mut i32) -> Hr;
type GetU64 = unsafe extern "system" fn(Raw, *mut u64) -> Hr;
type GetCom = unsafe extern "system" fn(Raw, *mut Raw) -> Hr;
type PutCom = unsafe extern "system" fn(Raw, Raw) -> Hr;
type NoArgs = unsafe extern "system" fn(Raw) -> Hr;
type Filter = unsafe extern "system" fn(Raw, *const u16, i32) -> Hr;

#[repr(C)]
pub(super) struct ICoreWebView2Environment {
    base: Unknown,
    pub create_controller: unsafe extern "system" fn(Raw, HWND, Raw) -> Hr,
    pub create_response:
        unsafe extern "system" fn(Raw, Raw, i32, *const u16, *const u16, *mut Raw) -> Hr,
    rest: [usize; 3],
}

#[repr(C)]
pub(super) struct ICoreWebView2Environment6 {
    base: ICoreWebView2Environment,
    environment2: [usize; 1],
    environment3: [usize; 2],
    environment4: [usize; 1],
    environment5: [usize; 2],
    pub create_print_settings: GetCom,
}

#[repr(C)]
pub(super) struct ICoreWebView2Controller {
    base: Unknown,
    is_visible: usize,
    pub put_visible: Bool,
    bounds: usize,
    pub put_bounds: unsafe extern "system" fn(Raw, RECT) -> Hr,
    zoom_factor: usize,
    zoom_and_bounds: [usize; 4],
    pub move_focus: Bool,
    pub add_move_focus_requested: AddEvent,
    pub remove_move_focus_requested: RemoveEvent,
    pub add_got_focus: AddEvent,
    pub remove_got_focus: RemoveEvent,
    lost_focus: [usize; 2],
    pub add_accelerator: AddEvent,
    pub remove_accelerator: RemoveEvent,
    parent_window: [usize; 2],
    pub notify_parent_position: NoArgs,
    pub close: NoArgs,
    pub webview: GetCom,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Color {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[repr(C)]
pub(super) struct ICoreWebView2Controller2 {
    base: ICoreWebView2Controller,
    default_background_color: usize,
    pub put_background: unsafe extern "system" fn(Raw, Color) -> Hr,
}

#[repr(C)]
pub(super) struct ICoreWebView2Controller4 {
    base: ICoreWebView2Controller2,
    controller3: [usize; 8],
    allow_external_drop: usize,
    pub put_allow_external_drop: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2 {
    base: Unknown,
    pub settings: GetCom,
    pub source: StringGet,
    pub navigate: StringSet,
    navigate_to_string: usize,
    pub add_navigation_starting: AddEvent,
    pub remove_navigation_starting: RemoveEvent,
    content_loading_source_history: [usize; 6],
    pub add_navigation_completed: AddEvent,
    pub remove_navigation_completed: RemoveEvent,
    pub add_frame_navigation_starting: AddEvent,
    pub remove_frame_navigation_starting: RemoveEvent,
    frame_navigation_completed_and_dialog: [usize; 4],
    pub add_permission_requested: AddEvent,
    pub remove_permission_requested: RemoveEvent,
    pub add_process_failed: AddEvent,
    pub remove_process_failed: RemoveEvent,
    pub add_start_script: unsafe extern "system" fn(Raw, *const u16, Raw) -> Hr,
    remove_start_script: usize,
    pub execute_script: unsafe extern "system" fn(Raw, *const u16, Raw) -> Hr,
    capture_reload_post: [usize; 4],
    pub add_web_message_received: AddEvent,
    pub remove_web_message_received: RemoveEvent,
    devtools_history_browser_process: [usize; 7],
    pub stop: NoArgs,
    pub add_new_window_requested: AddEvent,
    pub remove_new_window_requested: RemoveEvent,
    title_host_objects_devtools_fullscreen: [usize; 9],
    pub add_resource_requested: AddEvent,
    pub remove_resource_requested: RemoveEvent,
    pub add_resource_filter: Filter,
    remove_filter_window_close: [usize; 3],
}

#[repr(C)]
pub(super) struct ICoreWebView2_2 {
    base: ICoreWebView2,
    webview2_2: [usize; 7],
}

#[repr(C)]
pub(super) struct ICoreWebView2_7 {
    base: ICoreWebView2_2,
    webview2_3: [usize; 5],
    webview2_4: [usize; 4],
    webview2_5: [usize; 2],
    webview2_6: [usize; 1],
    pub print_to_pdf: unsafe extern "system" fn(Raw, *const u16, Raw, Raw) -> Hr,
}

#[repr(C)]
pub(super) struct ICoreWebView2_13 {
    base: ICoreWebView2_7,
    webview2_8: [usize; 7],
    webview2_9: [usize; 9],
    webview2_10: [usize; 2],
    webview2_11: [usize; 3],
    webview2_12: [usize; 3],
    pub profile: GetCom,
}

#[repr(C)]
pub(super) struct ICoreWebView2Profile {
    base: Unknown,
    profile_and_download_folder: [usize; 5],
    preferred_color_scheme: usize,
    pub put_preferred_color_scheme: unsafe extern "system" fn(Raw, i32) -> Hr,
}

pub(super) const PREFERRED_COLOR_SCHEME_LIGHT: i32 = 1;
pub(super) const PREFERRED_COLOR_SCHEME_DARK: i32 = 2;

#[repr(C)]
pub(super) struct ICoreWebView2_16 {
    base: ICoreWebView2_13,
    webview2_14: [usize; 3],
    webview2_15: [usize; 4],
    pub print: unsafe extern "system" fn(Raw, Raw, Raw) -> Hr,
    show_print_and_pdf_stream: [usize; 2],
}

#[repr(C)]
pub(super) struct ICoreWebView2_22 {
    base: ICoreWebView2_16,
    webview2_17: [usize; 1],
    webview2_18: [usize; 2],
    webview2_19: [usize; 2],
    webview2_20: [usize; 1],
    webview2_21: [usize; 1],
    pub add_resource_filter: unsafe extern "system" fn(Raw, *const u16, i32, i32) -> Hr,
}

#[repr(C)]
pub(super) struct ICoreWebView2Settings {
    base: Unknown,
    scripts_and_messages: [usize; 5],
    pub put_script_dialogs: Bool,
    status_bar: usize,
    pub put_status_bar: Bool,
    dev_tools: usize,
    pub put_dev_tools: Bool,
    context_menus: usize,
    pub put_context_menus: Bool,
    host_objects: usize,
    pub put_host_objects: Bool,
    zoom_control: usize,
    pub put_zoom_control: Bool,
    error_pages: usize,
    pub put_error_pages: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2Settings4 {
    base: ICoreWebView2Settings,
    settings2_user_agent: [usize; 2],
    browser_accelerators: usize,
    pub put_browser_accelerators: Bool,
    password_autosave: usize,
    pub put_password_autosave: Bool,
    general_autofill: usize,
    pub put_general_autofill: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2NavigationStartingEventArgs {
    base: Unknown,
    pub uri: StringGet,
    pub user_initiated: GetI32,
    pub is_redirected: GetI32,
    headers_and_cancel: [usize; 2],
    pub put_cancel: Bool,
    pub navigation_id: GetU64,
}

#[repr(C)]
pub(super) struct ICoreWebView2NavigationCompletedEventArgs {
    base: Unknown,
    pub success: GetI32,
    error_status: usize,
    pub navigation_id: GetU64,
}

#[repr(C)]
pub(super) struct ICoreWebView2NewWindowRequestedEventArgs {
    base: Unknown,
    pub uri: StringGet,
    window: [usize; 2],
    pub put_handled: Bool,
    handled: usize,
    pub user_initiated: GetI32,
}

#[repr(C)]
pub(super) struct ICoreWebView2WebMessageReceivedEventArgs {
    base: Unknown,
    pub source: StringGet,
    json: usize,
    pub message: StringGet,
}

#[repr(C)]
pub(super) struct ICoreWebView2ProcessFailedEventArgs {
    base: Unknown,
    pub kind: GetI32,
}

#[repr(C)]
pub(super) struct ICoreWebView2PermissionRequestedEventArgs {
    base: Unknown,
    permission: [usize; 4],
    pub put_state: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2WebResourceRequestedEventArgs {
    base: Unknown,
    pub request: GetCom,
    response: usize,
    pub put_response: PutCom,
}

#[repr(C)]
pub(super) struct ICoreWebView2WebResourceRequest {
    base: Unknown,
    pub uri: StringGet,
    put_uri: usize,
    pub method: StringGet,
}

#[repr(C)]
pub(super) struct ICoreWebView2AcceleratorKeyPressedEventArgs {
    base: Unknown,
    pub kind: GetI32,
    pub virtual_key: unsafe extern "system" fn(Raw, *mut u32) -> Hr,
    key_status_and_handled: [usize; 3],
    pub put_handled: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2MoveFocusRequestedEventArgs {
    base: Unknown,
    pub reason: GetI32,
    handled: usize,
    pub put_handled: Bool,
}

#[repr(C)]
pub(super) struct ICoreWebView2PrintSettings {
    base: Unknown,
    orientation: usize,
    pub put_orientation: Bool,
    scale: [usize; 2],
    page_width: usize,
    pub put_page_width: Scalar,
    page_height: usize,
    pub put_page_height: Scalar,
    margin_top: usize,
    pub put_margin_top: Scalar,
    margin_bottom: usize,
    pub put_margin_bottom: Scalar,
    margin_left: usize,
    pub put_margin_left: Scalar,
    margin_right: usize,
    pub put_margin_right: Scalar,
    backgrounds: usize,
    pub put_backgrounds: Bool,
    selection: [usize; 2],
    header_footer: usize,
    pub put_header_footer: Bool,
    header_title: usize,
    pub put_header_title: StringSet,
    footer_uri: usize,
    pub put_footer_uri: StringSet,
}

macro_rules! ids {
    ($($name:ident = $value:literal;)*) => { $(pub(super) const $name: GUID = GUID::from_u128($value);)* };
}
ids! {
    CONTROLLER2 = 0xc979903e_d4ca_4228_92eb_47ee3fa96eab;
    CONTROLLER4 = 0x97d418d5_a426_4e49_a151_e1a10f327d9e;
    ENVIRONMENT6 = 0xe59ee362_acbd_4857_9a8e_d3644d9459a9;
    SETTINGS4 = 0xcb56846c_4168_4d53_b04f_03b6d6796ff2;
    WEBVIEW7 = 0x79c24d83_09a3_45ae_9418_487f32a58740;
    WEBVIEW13 = 0xf75f09a8_667e_4983_88d6_c8773f315e84;
    WEBVIEW16 = 0x0eb34dc9_9f91_41e1_8639_95cd5943906b;
    WEBVIEW22 = 0xdb75dfc7_a857_4632_a398_6969dde26c0a;
    ENVIRONMENT_COMPLETED = 0x4e8a3389_c9d8_4bd2_b6b5_124fee6cc14d;
    CONTROLLER_COMPLETED = 0x6c4819f3_c9b7_4260_8127_c9f5bde7f68c;
    START_SCRIPT_COMPLETED = 0xb99369f3_9b11_47b5_bc6f_8e7895fcea17;
    SCRIPT_COMPLETED = 0x49511172_cc67_4bca_9923_137112f4c4cc;
    NAVIGATION_STARTING = 0x9adbe429_f36d_432b_9ddc_f8881fbd76e3;
    NAVIGATION_COMPLETED = 0xd33a35bf_1c49_4f98_93ab_006e0533fe1c;
    NEW_WINDOW_REQUESTED = 0xd4c185fe_c81c_4989_97af_2d3fa7ab5651;
    WEB_MESSAGE_RECEIVED = 0x57213f19_00e6_49fa_8e07_898ea01ecbd2;
    RESOURCE_REQUESTED = 0xab00b74c_15f1_4646_80e8_e76341d25d71;
    PROCESS_FAILED = 0x79e0aea4_990b_42d9_aa1d_0fcc2e5bc7f1;
    PERMISSION_REQUESTED = 0x15e1c6a3_c72a_4df3_91d7_d097fbec6bfd;
    ACCELERATOR_PRESSED = 0xb29c7e28_fa79_41a8_8e44_65811c76dcb2;
    MOVE_FOCUS_REQUESTED = 0x69035451_6dc7_4cb8_9bce_b2bd70ad289f;
    FOCUS_CHANGED = 0x05ea24bd_6452_4926_9014_4b82b498135d;
    PRINT_PDF_COMPLETED = 0x4c9f8229_8f93_444f_a711_2c0dfd6359d5;
    PRINT_COMPLETED = 0x8fd80075_ed08_42db_8570_f5d14977461e;
    OPTIONS = 0x2fde08a8_1e9a_4766_8c05_95a9ceb9d1c5;
}

fn same(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

unsafe fn query_one(this: Raw, iid: *const GUID, result: *mut Raw, matches: &GUID) -> Hr {
    if iid.is_null() || result.is_null() {
        return POINTER;
    }
    unsafe {
        result.write(ptr::null_mut());
        if !same(&*iid, &UNKNOWN) && !same(&*iid, matches) {
            return NO_INTERFACE;
        }
        (vtable::<Unknown>(this).add_ref)(this);
        result.write(this);
    }
    0
}

#[repr(C)]
struct CallbackVtable<A, B> {
    base: Unknown,
    invoke: unsafe extern "system" fn(Raw, A, B) -> Hr,
}
#[repr(C)]
struct Callback<A: 'static, B: 'static> {
    vtable: &'static CallbackVtable<A, B>,
    refs: AtomicU32,
    iid: GUID,
    handler: Box<dyn Fn(A, B) -> Result<(), Hr>>,
}

impl<A, B> Callback<A, B> {
    const VTABLE: CallbackVtable<A, B> = CallbackVtable {
        base: Unknown {
            query: Self::query,
            add_ref: Self::add_ref,
            release: Self::release,
        },
        invoke: Self::invoke,
    };

    unsafe extern "system" fn query(this: Raw, iid: *const GUID, result: *mut Raw) -> Hr {
        let callback = unsafe { &*this.cast::<Self>() };
        unsafe { query_one(this, iid, result, &callback.iid) }
    }
    unsafe extern "system" fn add_ref(this: Raw) -> u32 {
        unsafe { &*this.cast::<Self>() }
            .refs
            .fetch_add(1, Ordering::Relaxed)
            + 1
    }
    unsafe extern "system" fn release(this: Raw) -> u32 {
        let refs = unsafe { &*this.cast::<Self>() }
            .refs
            .fetch_sub(1, Ordering::AcqRel)
            - 1;
        if refs == 0 {
            drop(unsafe { Box::from_raw(this.cast::<Self>()) });
        }
        refs
    }
    unsafe extern "system" fn invoke(this: Raw, a: A, b: B) -> Hr {
        let callback = unsafe { &*this.cast::<Self>() };
        match catch_unwind(AssertUnwindSafe(|| (callback.handler)(a, b))) {
            Ok(Ok(())) => 0,
            Ok(Err(hr)) => hr,
            Err(_) => FAIL,
        }
    }
}

pub(super) fn callback<A: 'static, B: 'static>(
    iid: GUID,
    handler: impl Fn(A, B) -> Result<(), Hr> + 'static,
) -> Com {
    let callback = Box::new(Callback {
        vtable: &Callback::<A, B>::VTABLE,
        refs: AtomicU32::new(1),
        iid,
        handler: Box::new(handler),
    });
    unsafe { Com::from_owned(Box::into_raw(callback).cast()).unwrap() }
}

#[repr(C)]
struct ICoreWebView2EnvironmentOptions {
    base: Unknown,
    additional_arguments: StringGet,
    put_additional_arguments: StringSet,
    language: StringGet,
    put_language: StringSet,
    target_version: StringGet,
    put_target_version: StringSet,
    allow_sso: GetI32,
    put_allow_sso: Bool,
}
#[repr(C)]
struct Options {
    vtable: &'static ICoreWebView2EnvironmentOptions,
    refs: AtomicU32,
    args: Vec<u16>,
    language: Vec<u16>,
    version: Vec<u16>,
}

impl Options {
    const VTABLE: ICoreWebView2EnvironmentOptions = ICoreWebView2EnvironmentOptions {
        base: Unknown {
            query: Self::query,
            add_ref: Self::add_ref,
            release: Self::release,
        },
        additional_arguments: Self::args,
        put_additional_arguments: Self::put_string,
        language: Self::language,
        put_language: Self::put_string,
        target_version: Self::version,
        put_target_version: Self::put_string,
        allow_sso: Self::allow_sso,
        put_allow_sso: Self::put_sso,
    };
    unsafe extern "system" fn query(this: Raw, iid: *const GUID, result: *mut Raw) -> Hr {
        unsafe { query_one(this, iid, result, &OPTIONS) }
    }
    unsafe extern "system" fn add_ref(this: Raw) -> u32 {
        unsafe { &*this.cast::<Self>() }
            .refs
            .fetch_add(1, Ordering::Relaxed)
            + 1
    }
    unsafe extern "system" fn release(this: Raw) -> u32 {
        let refs = unsafe { &*this.cast::<Self>() }
            .refs
            .fetch_sub(1, Ordering::AcqRel)
            - 1;
        if refs == 0 {
            drop(unsafe { Box::from_raw(this.cast::<Self>()) });
        }
        refs
    }
    unsafe extern "system" fn args(this: Raw, out: *mut *mut u16) -> Hr {
        unsafe { Self::copy(&(*this.cast::<Self>()).args, out) }
    }
    unsafe extern "system" fn language(this: Raw, out: *mut *mut u16) -> Hr {
        unsafe { Self::copy(&(*this.cast::<Self>()).language, out) }
    }
    unsafe extern "system" fn version(this: Raw, out: *mut *mut u16) -> Hr {
        unsafe { Self::copy(&(*this.cast::<Self>()).version, out) }
    }
    unsafe fn copy(value: &[u16], out: *mut *mut u16) -> Hr {
        if out.is_null() {
            return POINTER;
        }
        let memory = unsafe { CoTaskMemAlloc(std::mem::size_of_val(value)).cast::<u16>() };
        unsafe { out.write(memory) };
        if memory.is_null() {
            return 0x8007000e_u32 as Hr;
        }
        unsafe { ptr::copy_nonoverlapping(value.as_ptr(), memory, value.len()) };
        0
    }
    unsafe extern "system" fn allow_sso(_: Raw, out: *mut i32) -> Hr {
        if out.is_null() {
            return POINTER;
        }
        unsafe { out.write(0) };
        0
    }
    unsafe extern "system" fn put_string(_: Raw, _: *const u16) -> Hr {
        NOT_IMPLEMENTED
    }
    unsafe extern "system" fn put_sso(_: Raw, _: i32) -> Hr {
        NOT_IMPLEMENTED
    }
}

pub(super) fn options(args: &str, german: bool, target_version: &str) -> Com {
    let options = Box::new(Options {
        vtable: &Options::VTABLE,
        refs: AtomicU32::new(1),
        args: wide(args),
        language: wide(if german { "de" } else { "en" }),
        version: wide(target_version),
    });
    unsafe { Com::from_owned(Box::into_raw(options).cast()).unwrap() }
}

// Diese Slots liegen hinter ausgelassenen SDK-Methoden. Ein versehentlich
// verschobener Slot muss bereits beim Übersetzen auffallen.
const _: () = {
    use std::mem::{offset_of, size_of};
    let slot = size_of::<usize>();
    assert!(offset_of!(ICoreWebView2, add_resource_filter) == 57 * slot);
    assert!(offset_of!(ICoreWebView2_7, print_to_pdf) == 80 * slot);
    assert!(offset_of!(ICoreWebView2_13, profile) == 105 * slot);
    assert!(offset_of!(ICoreWebView2Profile, put_preferred_color_scheme) == 9 * slot);
    assert!(offset_of!(ICoreWebView2_16, print) == 113 * slot);
    assert!(offset_of!(ICoreWebView2_22, add_resource_filter) == 123 * slot);
    assert!(offset_of!(ICoreWebView2Controller4, put_allow_external_drop) == 37 * slot);
    assert!(offset_of!(ICoreWebView2PrintSettings, put_footer_uri) == 28 * slot);
};
