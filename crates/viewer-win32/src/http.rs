//! Native HTTPS client for in-app update checks and binary downloads.
//!
//! - **Windows:** Uses built-in `winhttp.dll` (`WinHttpOpen` / `WinHttpSendRequest` /
//!   `WinHttpReadData`), automatically respecting system proxy settings, TLS 1.3,
//!   Windows root certificates, and HTTPS redirects with zero external C/OpenSSL deps.
//! - **macOS / Linux:** Uses system `curl` with streaming stdout reads for live progress.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::shell::Win32Error;

const USER_AGENT: &str = "Image-Viewer-Updater/1.0";

/// Performs an HTTPS GET request and returns the full response body in memory
/// (used for GitHub Releases API JSON and `SHA256SUMS.txt`).
pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, Win32Error> {
    let mut out = Vec::new();
    let mut noop = |_dl: u64, _total: Option<u64>| {};
    http_stream_get(url, &mut |chunk| {
        out.extend_from_slice(chunk);
        Ok(())
    }, &mut noop)?;
    Ok(out)
}

/// Streams an HTTPS GET response directly to `dest` on disk, invoking `on_progress(downloaded, total)`
/// on every chunk so the UI displays a smooth real-time progress bar.
pub fn http_download_to_file(
    url: &str,
    dest: &Path,
    on_progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, Win32Error> {
    let mut file = File::create(dest)
        .map_err(|e| Win32Error::Http(format!("Cannot create '{}': {e}", dest.display())))?;
    let total = http_stream_get(
        url,
        &mut |chunk| {
            file.write_all(chunk)
                .map_err(|e| Win32Error::Http(format!("Disk write error: {e}")))
        },
        on_progress,
    )?;
    file.flush()
        .map_err(|e| Win32Error::Http(format!("Flush error: {e}")))?;
    Ok(total)
}

#[cfg(windows)]
fn http_stream_get(
    url: &str,
    on_chunk: &mut dyn FnMut(&[u8]) -> Result<(), Win32Error>,
    on_progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, Win32Error> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::{
        URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
        WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpAddRequestHeaders,
        WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
    };

    const INTERNET_SCHEME_HTTPS: i32 = 2;

    struct WinHttpHandle(*mut c_void);
    impl Drop for WinHttpHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` was returned by a `WinHttp*` constructor and is owned exclusively
                // by this guard until drop.
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    let to_wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };

    let url_w = to_wide(url);
    let mut host_buf = vec![0u16; 512];
    let mut path_buf = vec![0u16; 2048];
    let mut extra_buf = vec![0u16; 1024];

    let mut comps = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszScheme: std::ptr::null_mut(),
        dwSchemeLength: 0,
        nScheme: 0,
        lpszHostName: host_buf.as_mut_ptr(),
        dwHostNameLength: host_buf.len() as u32,
        nPort: 0,
        lpszUserName: std::ptr::null_mut(),
        dwUserNameLength: 0,
        lpszPassword: std::ptr::null_mut(),
        dwPasswordLength: 0,
        lpszUrlPath: path_buf.as_mut_ptr(),
        dwUrlPathLength: path_buf.len() as u32,
        lpszExtraInfo: extra_buf.as_mut_ptr(),
        dwExtraInfoLength: extra_buf.len() as u32,
    };

    // SAFETY: `url_w` is NUL-terminated UTF-16 and all output buffers are valid with matching lengths.
    let cracked = unsafe { WinHttpCrackUrl(url_w.as_ptr(), 0, 0, &raw mut comps) };
    if cracked == 0 {
        // SAFETY: `GetLastError` is always safe to call.
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!("Invalid update URL (code {err})")));
    }

    let host = String::from_utf16_lossy(&host_buf[..comps.dwHostNameLength as usize]);
    let mut full_path = String::from_utf16_lossy(&path_buf[..comps.dwUrlPathLength as usize]);
    if comps.dwExtraInfoLength > 0 {
        full_path.push_str(&String::from_utf16_lossy(
            &extra_buf[..comps.dwExtraInfoLength as usize],
        ));
    }
    if full_path.is_empty() {
        full_path.push('/');
    }
    let is_https = comps.nScheme == INTERNET_SCHEME_HTTPS;
    let port = comps.nPort;

    let ua_w = to_wide(USER_AGENT);
    // SAFETY: Standard WinHTTP session initialization with NUL-terminated user-agent string.
    let session = WinHttpHandle(unsafe {
        WinHttpOpen(
            ua_w.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        )
    });
    if session.0.is_null() {
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!("WinHttpOpen failed (code {err})")));
    }

    // Generous connect/receive timeouts (15s resolve/connect, 60s receive for large assets)
    // SAFETY: `session.0` is a valid non-null WinHTTP session handle.
    unsafe {
        let _ = WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 60_000);
    }

    let host_w = to_wide(&host);
    // SAFETY: `session.0` is valid and `host_w` is NUL-terminated UTF-16.
    let connect = WinHttpHandle(unsafe { WinHttpConnect(session.0, host_w.as_ptr(), port, 0) });
    if connect.0.is_null() {
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!("Connection failed (code {err})")));
    }

    let verb_w = to_wide("GET");
    let path_w = to_wide(&full_path);
    let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
    // SAFETY: `connect.0` is valid; verb and path are NUL-terminated UTF-16.
    let request = WinHttpHandle(unsafe {
        WinHttpOpenRequest(
            connect.0,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        )
    });
    if request.0.is_null() {
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!(
            "WinHttpOpenRequest failed (code {err})"
        )));
    }

    // Allow HTTPS->HTTPS redirects (GitHub Releases redirects to objects.githubusercontent.com)
    let redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
    // SAFETY: `redirect_policy` is a valid 4-byte DWORD option value for `WINHTTP_OPTION_REDIRECT_POLICY`.
    unsafe {
        let _ = WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&raw const redirect_policy).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
    }

    let headers_w = to_wide("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
    // SAFETY: `headers_w` is NUL-terminated UTF-16.
    unsafe {
        let _ = WinHttpAddRequestHeaders(
            request.0,
            headers_w.as_ptr(),
            u32::MAX,
            WINHTTP_ADDREQ_FLAG_ADD,
        );
    }

    // SAFETY: `request.0` is a valid request handle; no request body is sent.
    let sent = unsafe {
        WinHttpSendRequest(
            request.0,
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            0,
            0,
        )
    };
    if sent == 0 {
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!(
            "Could not reach GitHub (code {err})"
        )));
    }

    // SAFETY: `request.0` has been sent successfully.
    let received = unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) };
    if received == 0 {
        let err = unsafe { GetLastError() };
        return Err(Win32Error::Http(format!(
            "No response from GitHub (code {err})"
        )));
    }

    // Check HTTP status code
    let mut status_code: u32 = 0;
    let mut status_len = std::mem::size_of::<u32>() as u32;
    // SAFETY: `status_code` is a 4-byte DWORD matching `WINHTTP_QUERY_FLAG_NUMBER`.
    unsafe {
        let _ = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            (&raw mut status_code).cast::<c_void>(),
            &raw mut status_len,
            std::ptr::null_mut(),
        );
    }
    if !(200..300).contains(&status_code) {
        return Err(Win32Error::Http(format!("HTTP {status_code}")));
    }

    // Query optional Content-Length header for exact progress bars
    let mut content_len: u32 = 0;
    let mut cl_size = std::mem::size_of::<u32>() as u32;
    // SAFETY: `content_len` is a 4-byte DWORD matching `WINHTTP_QUERY_FLAG_NUMBER`.
    let has_cl = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            (&raw mut content_len).cast::<c_void>(),
            &raw mut cl_size,
            std::ptr::null_mut(),
        )
    };
    let total_expected = if has_cl != 0 && content_len > 0 {
        Some(u64::from(content_len))
    } else {
        None
    };

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    on_progress(0, total_expected);

    loop {
        let mut avail: u32 = 0;
        // SAFETY: `request.0` is ready for reading; `avail` receives available byte count.
        if unsafe { WinHttpQueryDataAvailable(request.0, &raw mut avail) } == 0 {
            let err = unsafe { GetLastError() };
            return Err(Win32Error::Http(format!("Download interrupted (code {err})")));
        }
        if avail == 0 {
            break;
        }
        let to_read = (avail as usize).min(buf.len()) as u32;
        let mut read_now: u32 = 0;
        // SAFETY: `buf` has at least `to_read` bytes of writable capacity.
        if unsafe {
            WinHttpReadData(
                request.0,
                buf.as_mut_ptr().cast::<c_void>(),
                to_read,
                &raw mut read_now,
            )
        } == 0
        {
            let err = unsafe { GetLastError() };
            return Err(Win32Error::Http(format!("Read error (code {err})")));
        }
        if read_now == 0 {
            break;
        }
        on_chunk(&buf[..read_now as usize])?;
        downloaded = downloaded.saturating_add(u64::from(read_now));
        on_progress(downloaded, total_expected);
    }

    Ok(downloaded)
}

#[cfg(not(windows))]
fn http_stream_get(
    url: &str,
    on_chunk: &mut dyn FnMut(&[u8]) -> Result<(), Win32Error>,
    on_progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, Win32Error> {
    use std::io::Read;
    use std::process::{Command, Stdio};

    let mut child = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "15",
            "-A",
            USER_AGENT,
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Win32Error::Http(format!("curl launch failed: {e}")))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| Win32Error::Http("Failed to capture curl output".to_owned()))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    on_progress(0, None);

    loop {
        let n = stdout
            .read(&mut buf)
            .map_err(|e| Win32Error::Http(format!("Stream read error: {e}")))?;
        if n == 0 {
            break;
        }
        on_chunk(&buf[..n])?;
        downloaded = downloaded.saturating_add(n as u64);
        on_progress(downloaded, None);
    }

    let status = child
        .wait()
        .map_err(|e| Win32Error::Http(format!("curl wait error: {e}")))?;
    if !status.success() {
        return Err(Win32Error::Http(format!("Download failed ({status})")));
    }
    Ok(downloaded)
}
