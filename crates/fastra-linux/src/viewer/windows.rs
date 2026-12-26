//! Decoderprozess für GdkPixbuf/librsvg und Poppler. GTK erhält nur RGB-Pixel.
use super::*;
use gtk::{
    cairo,
    gdk_pixbuf::PixbufLoader,
    glib::{self, translate::ToGlibPtr},
    prelude::*,
};
use serde::{Deserialize, Serialize};
use std::{cell::Cell, ffi::c_void, io::Write, rc::Rc};

const SWITCH: &str = "--fastra-win-preview-worker-v1";

#[derive(Deserialize, Serialize)]
pub(super) struct Info {
    pub(super) pages: u32,
    pub(super) width: f64,
    pub(super) height: f64,
}

pub(super) fn decode(
    kind: Kind,
    bytes: &[u8],
    page: u32,
    edge: u32,
    convert: bool,
    asset: bool,
    pixel_limit: u64,
    cancel: &Cancellation,
) -> Result<(Info, Vec<u8>), Error> {
    cancel.check()?;
    let name = match kind {
        Kind::Image => "image",
        Kind::Svg => "svg",
        Kind::Pdf => "pdf",
    };
    let cache_path = crate::platform::app_home("XDG_CACHE_HOME", ".cache")
        .ok_or(Error::Invalid)?
        .join("preview-cache");
    let cache = crate::windows_native::files::PrivateDirectory::open(&cache_path)?;
    let temporary = tempfile::Builder::new()
        .prefix("fastra-viewer-")
        .tempdir_in(cache.location())?;
    let directory =
        crate::windows_native::files::PrivateDirectory::open(&temporary.path().join("input"))?;
    directory.publish("preview.bin", bytes)?;
    let path = directory.location().join("preview.bin");
    let exe = std::env::current_exe()?;
    let arguments = [
        SWITCH.into(),
        path.into_os_string(),
        name.into(),
        page.to_string().into(),
        edge.to_string().into(),
        u8::from(convert).to_string().into(),
        u8::from(asset).to_string().into(),
        pixel_limit.to_string().into(),
    ];
    let output = fastra_process::run(
        &exe,
        exe.parent().ok_or(Error::Invalid)?,
        &arguments,
        fastra_process::Policy {
            timeout: Duration::from_secs(12),
            stdout_bytes: OUTPUT_BYTES,
            stderr_bytes: 4096,
            ..Default::default()
        },
        &cancel.process,
        &Default::default(),
    )
    .map_err(|error| match error {
        fastra_process::Error::Cancelled(_) => Error::Cancelled,
        fastra_process::Error::OutputLimit(_) | fastra_process::Error::TimedOut(_) => Error::Limit,
        error => Error::Backend(error.to_string()),
    })?;
    if output.exit_code == Some(3) {
        return Err(Error::Missing(if kind == Kind::Pdf {
            "Poppler (libpoppler-glib-8.dll)"
        } else {
            "GdkPixbuf/librsvg"
        }));
    }
    if output.exit_code == Some(4) {
        return Err(Error::Limit);
    }
    if !output.success() || output.stdout_truncated {
        return Err(Error::Invalid);
    }
    let mut bytes = output.stdout;
    let offset = bytes
        .iter()
        .take(256)
        .position(|byte| *byte == b'\n')
        .ok_or(Error::Invalid)?;
    let info: Info = serde_json::from_slice(&bytes[..offset]).map_err(|_| Error::Invalid)?;
    if !(1..=MAX_PAGES).contains(&info.pages) {
        return Err(Error::Limit);
    }
    Geometry::checked(info.width, info.height)?;
    Ok((info, bytes.split_off(offset + 1)))
}

pub(crate) fn worker_entry() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != SWITCH {
        return None;
    }
    let run = || -> Result<(), Error> {
        if !crate::windows_native::worker_limits(768 * 1024 * 1024, 10) {
            return Err(Error::Limit);
        }
        let mut args = args;
        let path = PathBuf::from(args.next().ok_or(Error::Invalid)?);
        let kind = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
            Some("pdf") => Kind::Pdf,
            Some("svg") => Kind::Svg,
            Some("image") => Kind::Image,
            _ => return Err(Error::Invalid),
        };
        let mut number = || {
            args.next()
                .and_then(|value| value.to_str()?.parse::<u64>().ok())
                .ok_or(Error::Invalid)
        };
        let page = u32::try_from(number()?).map_err(|_| Error::Invalid)?;
        let edge = u32::try_from(number()?).map_err(|_| Error::Invalid)?;
        let convert = number()? == 1;
        let asset = number()? == 1;
        let pixel_limit = number()?.min(INPUT_PIXELS);
        if edge > OUTPUT_EDGE || page == 0 || pixel_limit == 0 {
            return Err(Error::Limit);
        }
        let file = crate::windows_native::files::open(&path, false)?;
        let mut input = Vec::new();
        file.take(SOURCE_BYTES as u64 + 1).read_to_end(&mut input)?;
        if input.len() > SOURCE_BYTES {
            return Err(Error::Limit);
        }
        let (info, data) = match kind {
            Kind::Pdf => pdf(&input, page, edge)?,
            Kind::Image | Kind::Svg => pixels(kind, &input, edge, convert, asset, pixel_limit)?,
        };
        let mut out = std::io::stdout().lock();
        serde_json::to_writer(&mut out, &info).map_err(|_| Error::Invalid)?;
        out.write_all(b"\n")?;
        out.write_all(&data)?;
        out.flush()?;
        Ok(())
    };
    Some(match run() {
        Ok(()) => 0,
        Err(Error::Missing(_)) => 3,
        Err(Error::Limit) => 4,
        Err(_) => 2,
    })
}

fn scaled(width: f64, height: f64, edge: u32) -> (i32, i32) {
    let scale = f64::from(edge) / width.max(height);
    (
        (width * scale).round().max(1.) as i32,
        (height * scale).round().max(1.) as i32,
    )
}

fn ppm(
    width: i32,
    height: i32,
    row_stride: usize,
    channels: usize,
    bytes: &[u8],
    cairo: bool,
) -> Result<Vec<u8>, Error> {
    let pixel_count = u64::try_from(width).unwrap_or(0) * u64::try_from(height).unwrap_or(0);
    if pixel_count == 0 || pixel_count > OUTPUT_PIXELS {
        return Err(Error::Limit);
    }
    let mut rgb = format!("P6\n{width} {height}\n255\n").into_bytes();
    rgb.reserve(pixel_count as usize * 3);
    for row in 0..height as usize {
        let start = row * row_stride;
        let data = bytes
            .get(start..start + width as usize * channels)
            .ok_or(Error::Invalid)?;
        for pixel in data.chunks_exact(channels) {
            if cairo {
                rgb.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
            } else if channels == 4 {
                let opacity = u16::from(pixel[3]);
                rgb.extend(pixel[..3].iter().map(|channel| {
                    ((u16::from(*channel) * opacity + 255 * (255 - opacity)) / 255) as u8
                }));
            } else {
                rgb.extend_from_slice(pixel);
            }
        }
    }
    Ok(rgb)
}

fn pixels(
    kind: Kind,
    bytes: &[u8],
    edge: u32,
    convert: bool,
    asset: bool,
    pixel_limit: u64,
) -> Result<(Info, Vec<u8>), Error> {
    let format = if kind == Kind::Svg {
        check_svg(bytes)?;
        "svg"
    } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        "tiff"
    } else if bytes.get(4..8) == Some(b"ftyp") {
        "heif"
    } else {
        image_format(bytes)?
    };
    let loader =
        PixbufLoader::with_type(format).map_err(|_| Error::Missing("GdkPixbuf/librsvg"))?;
    let dimensions = Rc::new(Cell::new((0, 0)));
    let observed = dimensions.clone();
    loader.connect_size_prepared(move |loader, width, height| {
        observed.set((width, height));
        let count = u64::try_from(width).unwrap_or(0) * u64::try_from(height).unwrap_or(0);
        let size = if count == 0 || count > pixel_limit {
            (1, 1)
        } else if edge != 0 {
            scaled(width.into(), height.into(), edge)
        } else if !convert {
            (1, 1)
        } else {
            (width, height)
        };
        loader.set_size(size.0, size.1);
    });
    loader.write(bytes).map_err(|_| Error::Invalid)?;
    loader.close().map_err(|_| Error::Invalid)?;
    let (width, height) = dimensions.get();
    Geometry::checked(width.into(), height.into())?;
    if (width as u64) * (height as u64) > pixel_limit {
        return Err(Error::Limit);
    }
    let animated = loader
        .animation()
        .is_some_and(|animation| !animation.is_static_image());

    // Der Decoder gibt für GIF eine begrenzte Vorschau des ersten Bildes aus.
    // Das unveränderte Original bleibt erhalten; unbekannte Animationsbudgets
    // werden beim Rich-Import vorsichtshalber abgewiesen.
    if animated && asset {
        return Err(Error::Limit);
    }
    let bitmap = loader.pixbuf().ok_or(Error::Invalid)?;
    let output = if convert {
        bitmap
            .save_to_bufferv("png", &[])
            .map_err(|_| Error::Invalid)?
    } else if edge != 0 {
        let bytes = bitmap.read_pixel_bytes();
        ppm(
            bitmap.width(),
            bitmap.height(),
            bitmap.rowstride() as usize,
            bitmap.n_channels() as usize,
            bytes.as_ref(),
            false,
        )?
    } else {
        Vec::new()
    };
    Ok((
        Info {
            pages: 1,
            width: width.into(),
            height: height.into(),
        },
        output,
    ))
}

fn pdf(input: &[u8], page: u32, edge: u32) -> Result<(Info, Vec<u8>), Error> {
    use windows_sys::Win32::{
        Foundation::FreeLibrary,
        System::LibraryLoader::{
            GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_APPLICATION_DIR,
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        },
    };
    if !input.starts_with(b"%PDF-") {
        return Err(Error::Invalid);
    }
    struct Module(windows_sys::Win32::Foundation::HMODULE);
    impl Drop for Module {
        fn drop(&mut self) {
            unsafe { FreeLibrary(self.0) };
        }
    }
    let name = "libpoppler-glib-8.dll";
    let library = unsafe {
        LoadLibraryExW(
            crate::windows_native::wide(name).as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if library.is_null() {
        return Err(Error::Missing(name));
    }
    let module = Module(library);
    macro_rules! function {
        ($name:literal, $kind:ty) => {{
            let symbol = unsafe { GetProcAddress(module.0, $name.as_ptr().cast()) }
                .ok_or(Error::Missing(name))?;
            unsafe { std::mem::transmute::<_, $kind>(symbol) }
        }};
    }
    let create = function!(
        c"poppler_document_new_from_bytes",
        unsafe extern "C" fn(
            *mut glib::ffi::GBytes,
            *const i8,
            *mut *mut glib::ffi::GError,
        ) -> *mut c_void
    );
    let count = function!(
        c"poppler_document_get_n_pages",
        unsafe extern "C" fn(*mut c_void) -> i32
    );
    let get_page = function!(
        c"poppler_document_get_page",
        unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void
    );
    let get_size = function!(
        c"poppler_page_get_size",
        unsafe extern "C" fn(*mut c_void, *mut f64, *mut f64)
    );
    let render = function!(
        c"poppler_page_render",
        unsafe extern "C" fn(*mut c_void, *mut cairo::ffi::cairo_t)
    );
    struct Object(*mut c_void);
    impl Drop for Object {
        fn drop(&mut self) {
            unsafe { glib::gobject_ffi::g_object_unref(self.0.cast()) };
        }
    }
    let bytes = glib::Bytes::from(input);
    let document = unsafe {
        create(
            bytes.to_glib_none().0,
            std::ptr::null(),
            std::ptr::null_mut(),
        )
    };
    if document.is_null() {
        return Err(Error::Invalid);
    }
    let document = Object(document);
    let pages = unsafe { count(document.0) };
    if pages < 1 || pages as u32 > MAX_PAGES || page > pages as u32 {
        return Err(Error::Limit);
    }
    let page = unsafe { get_page(document.0, page as i32 - 1) };
    if page.is_null() {
        return Err(Error::Invalid);
    }
    let page = Object(page);
    let (mut width, mut height) = (0., 0.);
    unsafe { get_size(page.0, &mut width, &mut height) };
    Geometry::checked(width, height)?;
    let info = Info {
        pages: pages as u32,
        width: width * 96. / 72.,
        height: height * 96. / 72.,
    };
    if edge == 0 {
        return Ok((info, Vec::new()));
    }
    let (w, h) = scaled(width, height, edge);
    if i64::from(w) * i64::from(h) > OUTPUT_PIXELS as i64 {
        return Err(Error::Limit);
    }
    let mut surface =
        cairo::ImageSurface::create(cairo::Format::Rgb24, w, h).map_err(|_| Error::Limit)?;
    {
        let context = cairo::Context::new(&surface).map_err(|_| Error::Invalid)?;
        context.set_source_rgb(1., 1., 1.);
        context.paint().map_err(|_| Error::Invalid)?;
        context.scale(f64::from(w) / width, f64::from(h) / height);
        unsafe { render(page.0, context.to_raw_none()) };
        context.status().map_err(|_| Error::Invalid)?;
    }
    let stride = surface.stride() as usize;
    let data = surface.data().map_err(|_| Error::Invalid)?;
    Ok((info, ppm(w, h, stride, 4, &data, true)?))
}
