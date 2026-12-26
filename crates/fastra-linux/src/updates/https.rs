//! Beschränkter HTTPS-Abruf. Die WinHTTP-Standardeinstellungen prüfen TLS-Zertifikate.
use gtk::glib;
use std::{
    ffi::c_void,
    io::{self, Write},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(raw: *mut c_void) -> io::Result<Self> {
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(raw))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn win(value: i32) -> io::Result<()> {
    if value == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub(super) fn copy(url: &str, max_bytes: u64, mut output: impl Write) -> io::Result<u64> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "Invalid HTTPS update address");
    if url
        .chars()
        .any(|character| character.is_control() || matches!(character, '\\' | '"'))
    {
        return Err(invalid());
    }
    let uri = glib::Uri::parse(url, glib::UriFlags::ENCODED).map_err(|_| invalid())?;
    if uri.scheme().as_str() != "https" || uri.userinfo().is_some() || uri.fragment().is_some() {
        return Err(invalid());
    }
    let wide = crate::windows_native::wide;
    let host = uri
        .host()
        .filter(|host| !host.is_empty())
        .ok_or_else(invalid)?;
    let port = if uri.port() == -1 {
        443
    } else {
        u16::try_from(uri.port()).map_err(|_| invalid())?
    };
    let mut target = uri.path().to_string();
    if target.is_empty() {
        target.push('/');
    }
    if let Some(query) = uri.query() {
        target.push('?');
        target.push_str(&query);
    }
    let session = Handle::new(unsafe {
        WinHttpOpen(
            wide("Fastra Windows Update").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        )
    })?;
    unsafe {
        win(WinHttpSetTimeouts(
            session.0, 10_000, 15_000, 15_000, 20_000,
        ))?
    };
    let connection =
        Handle::new(unsafe { WinHttpConnect(session.0, wide(&host).as_ptr(), port, 0) })?;
    let request = Handle::new(unsafe {
        WinHttpOpenRequest(
            connection.0,
            wide("GET").as_ptr(),
            wide(&target).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        )
    })?;
    // GitHub-Release-Assets nutzen HTTPS-Weiterleitungen auf den Asset-Host.
    // HTTP-Downgrades bleiben explizit gesperrt.
    let redirects = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
    unsafe {
        win(WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&redirects as *const u32).cast(),
            4,
        ))?;
        win(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        win(WinHttpReceiveResponse(request.0, null_mut()))?;
    }
    let mut status = 0u32;
    let mut bytes = 4;
    unsafe {
        win(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut bytes,
            null_mut(),
        ))?;
    }
    if status != 200 {
        return Err(io::Error::other(format!("HTTP {status}")));
    }
    let deadline =
        Instant::now() + Duration::from_secs(if max_bytes > 1024 * 1024 { 600 } else { 45 });
    let mut buffer = [0; 32768];
    let mut total = 0u64;
    loop {
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let mut read = 0;
        unsafe {
            win(WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
            ))?
        };
        if read == 0 {
            return Ok(total);
        }
        total += u64::from(read);
        if total > max_bytes {
            return Err(io::Error::other("Update exceeds byte limit"));
        }
        output.write_all(&buffer[..read as usize])?;
    }
}
