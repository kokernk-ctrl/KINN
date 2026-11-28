//! kinn-ffi — C-ABI bridge to the Kin compiler and VM.
//!
//! One small surface, three hosts:
//!
//! - **WebAssembly** (`wasm32-unknown-unknown`): KINN Studio loads the
//!   `kinn.wasm` build of this crate and runs the real compiler in the
//!   browser, offline.
//! - **Android** (`aarch64-linux-android`): the KINN Studio app bundles
//!   `libkinn_ffi.so` and calls the same functions through JNI.
//! - **Native** (desktop tests): Rust integration tests call the
//!   functions directly, so the bridge itself is tested like everything
//!   else in KINN.
//!
//! ## Memory protocol
//!
//! Strings cross the boundary as `(ptr, len)` UTF-8 byte ranges the host
//! wrote into memory obtained from [`kinn_alloc`]. Results come back as
//! a length-prefixed buffer: 4 little-endian bytes with the byte length,
//! followed by that many UTF-8 bytes (JSON). Every result pointer must
//! be released with [`kinn_free`].
//!
//! ## Modules
//!
//! Single-file compilation is always available. Multi-file projects work
//! by pre-registering module sources with [`kinn_set_module`] (paths as
//! they appear in `import "..."` statements, resolved by the compiler's
//! own project loader) and clearing them with [`kinn_clear_modules`]
//! between runs.
//!
//! The exported functions never unwind: panics are caught and reported
//! as an `E5xxx` diagnostic inside the JSON result.

use kinc::ast::Mode;
use kinc::backend::OutputFile;
use kinc::diagnostics::{render_project, Diagnostic};
use kinc::driver;
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

/// Result layout: [u32 length (LE)][UTF-8 JSON].
const LEN_PREFIX: usize = 4;

// ---------------------------------------------------------------------------
// Module registry
// ---------------------------------------------------------------------------

fn modules() -> &'static Mutex<HashMap<String, String>> {
    static MODULES: std::sync::OnceLock<Mutex<HashMap<String, String>>> =
        std::sync::OnceLock::new();
    MODULES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register a module source under a project-relative path
/// (e.g. `"math.kin"`). Later registrations replace earlier ones.
///
/// # Safety
/// `src` must point to `src_len` readable bytes. The bytes are copied
/// before returning.
#[no_mangle]
pub unsafe extern "C" fn kinn_set_module(path_ptr: *const u8, path_len: usize, src_ptr: *const u8, src_len: usize) {
    let path = String::from_utf8_lossy(std::slice::from_raw_parts(path_ptr, path_len)).into_owned();
    let src = String::from_utf8_lossy(std::slice::from_raw_parts(src_ptr, src_len)).into_owned();
    modules().lock().unwrap().insert(path, src);
}

/// Forget all registered modules.
#[no_mangle]
pub extern "C" fn kinn_clear_modules() {
    modules().lock().unwrap().clear();
}

// ---------------------------------------------------------------------------
// Allocation
// ---------------------------------------------------------------------------

/// Allocate `len` bytes the host can write source text into. Release
/// with [`kinn_free`] (result buffers own their memory and are freed
/// separately).
///
/// # Safety
/// The returned pointer is valid for `len` bytes until freed. A zero
/// length returns a dangling-but-aligned pointer.
#[no_mangle]
pub extern "C" fn kinn_alloc(len: usize) -> *mut u8 {
    let mut buf: Vec<u8> = Vec::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Free a buffer obtained from [`kinn_alloc`] or a result pointer.
///
/// # Safety
/// `ptr` must come from [`kinn_alloc`] or a result of [`kinn_check`] /
/// [`kinn_run`] / [`kinn_check_text`], with the exact total length it
/// was created with, and must not be freed twice.
#[no_mangle]
pub unsafe extern "C" fn kinn_free(ptr: *mut u8, len: usize) {
    if len == 0 {
        return;
    }
    drop(Vec::from_raw_parts(ptr, len, len));
}

// ---------------------------------------------------------------------------
// JSON output
// ---------------------------------------------------------------------------

/// Minimal JSON string escaping (control characters become \u escapes).
fn json_escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    json_escape(s, &mut out);
    out.push('"');
    out
}

fn diags_json(diags: &[Diagnostic]) -> String {
    let mut out = String::from("[");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"severity\":{},\"code\":{},\"message\":{},\"file\":{},\"line\":{},\"col\":{},\"len\":{}}}",
            json_str(d.severity.label()),
            json_str(d.code),
            json_str(&d.message),
            json_str(&d.file),
            d.line,
            d.col,
            d.len
        ));
    }
    out.push(']');
    out
}

/// Render diagnostics in the human-readable CLI style (used by hosts
/// that want preformatted output).
fn diags_text(diags: &[Diagnostic], sources: &HashMap<String, String>, mode: Mode) -> String {
    render_project(diags, sources, mode)
}

// ---------------------------------------------------------------------------
// Entry points
// ---------------------------------------------------------------------------

/// Pack a JSON payload into the length-prefixed result buffer.
fn pack(json: String) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(LEN_PREFIX + json.len());
    bytes.extend_from_slice(&(json.len() as u32).to_le_bytes());
    bytes.extend_from_slice(json.as_bytes());
    bytes
}

/// Read host-provided source bytes as UTF-8.
///
/// # Safety
/// `ptr` must point to `len` readable bytes.
unsafe fn take_string(ptr: *const u8, len: usize) -> String {
    String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len)).into_owned()
}

/// Internal panic-safe run of a closure producing JSON.
fn ffi_entry(f: impl FnOnce() -> String) -> *mut u8 {
    let json = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(json) => json,
        Err(_) => format!(
            "{{\"ok\":false,\"diagnostics\":[{{\"severity\":\"error\",\"code\":\"E5000\",\"message\":\"internal compiler panic (please report this)\",\"file\":\"\",\"line\":0,\"col\":0,\"len\":0}}]}}"
        ),
    };
    let mut bytes = pack(json);
    let ptr = bytes.as_mut_ptr();
    std::mem::forget(bytes);
    // SAFETY contract: host frees with kinn_free(ptr, len).
    ptr
}

/// Compile a project and return diagnostics as JSON.
///
/// JSON: `{"ok": bool, "mode": "B"|"S"|"A", "diagnostics": [...],
/// "text": "<preformatted diagnostics>"}`.
///
/// # Safety
/// `src_ptr` must point to `src_len` readable bytes. Free the result
/// with [`kinn_free`] using the length stored in its first four bytes.
#[no_mangle]
pub unsafe extern "C" fn kinn_check(src_ptr: *const u8, src_len: usize, entry_ptr: *const u8, entry_len: usize) -> *mut u8 {
    ffi_entry(|| {
        let src = take_string(src_ptr, src_len);
        let entry = if entry_len == 0 {
            "main.kin".to_string()
        } else {
            take_string(entry_ptr, entry_len)
        };
        let registry = modules().lock().unwrap().clone();
        let mut loader = |path: &str| -> Result<String, String> {
            registry
                .get(path)
                .cloned()
                .ok_or_else(|| "module not registered with kinn_set_module".to_string())
        };
        let (compiled, diags) = driver::compile_project(&entry, &src, &mut loader);
        let has_err = diags.iter().any(|d| d.is_error());
        let mode = compiled.as_ref().map(|c| c.mode).unwrap_or(Mode::S);
        let sources = compiled
            .as_ref()
            .map(|c| c.sources.clone())
            .unwrap_or_default();
        format!(
            "{{\"ok\":{},\"mode\":{},\"diagnostics\":{},\"text\":{}}}",
            !has_err,
            json_str(mode.as_str()),
            diags_json(&diags),
            json_str(&diags_text(&diags, &sources, mode))
        )
    })
}

/// Compile and execute, capturing program output.
///
/// JSON: `{"ok": bool, "exitCode": 0|1|3, "stdout": "...",
/// "diagnostics": [...], "text": "<preformatted diagnostics>"}`.
/// `exitCode` mirrors the CLI: 0 ok, 1 compile diagnostics, 3 runtime
/// error.
///
/// # Safety
/// See [`kinn_check`].
#[no_mangle]
pub unsafe extern "C" fn kinn_run(src_ptr: *const u8, src_len: usize, entry_ptr: *const u8, entry_len: usize) -> *mut u8 {
    ffi_entry(|| {
        let src = take_string(src_ptr, src_len);
        let entry = if entry_len == 0 {
            "main.kin".to_string()
        } else {
            take_string(entry_ptr, entry_len)
        };
        let registry = modules().lock().unwrap().clone();
        let mut loader = |path: &str| -> Result<String, String> {
            registry
                .get(path)
                .cloned()
                .ok_or_else(|| "module not registered with kinn_set_module".to_string())
        };
        let (compiled, diags) = driver::compile_project(&entry, &src, &mut loader);
        let mode = compiled.as_ref().map(|c| c.mode).unwrap_or(Mode::S);

        match compiled {
            None => format!(
                "{{\"ok\":false,\"exitCode\":1,\"stdout\":{},\"diagnostics\":{},\"text\":{}}}",
                json_str(""),
                diags_json(&diags),
                json_str(&diags_text(&diags, &HashMap::new(), mode))
            ),
            Some(c) => {
                let mut out: Vec<u8> = Vec::new();
                match kinrt::run(&c.module, &mut out) {
                    Ok(()) => format!(
                        "{{\"ok\":true,\"exitCode\":0,\"stdout\":{},\"diagnostics\":{},\"text\":{}}}",
                        json_str(&String::from_utf8_lossy(&out)),
                        diags_json(&diags),
                        json_str(&diags_text(&diags, &c.sources, mode))
                    ),
                    Err(e) => format!(
                        "{{\"ok\":false,\"exitCode\":3,\"stdout\":{},\"runtimeError\":{{\"code\":{},\"message\":{},\"line\":{}}},\"diagnostics\":{},\"text\":{}}}",
                        json_str(&String::from_utf8_lossy(&out)),
                        json_str(e.code),
                        json_str(&e.message),
                        e.line,
                        diags_json(&diags),
                        json_str(&diags_text(&diags, &c.sources, mode))
                    ),
                }
            }
        }
    })
}

/// Compile with human-readable output only (no JSON): returns the
/// rendered diagnostics, or `""` plus `ok` in JSON — see [`kinn_check`].
/// Kept as a separate entry point for hosts that only display text.
///
/// # Safety
/// See [`kinn_check`].
#[no_mangle]
pub unsafe extern "C" fn kinn_check_text(src_ptr: *const u8, src_len: usize, entry_ptr: *const u8, entry_len: usize) -> *mut u8 {
    ffi_entry(|| {
        let src = take_string(src_ptr, src_len);
        let entry = if entry_len == 0 {
            "main.kin".to_string()
        } else {
            take_string(entry_ptr, entry_len)
        };
        let registry = modules().lock().unwrap().clone();
        let mut loader = |path: &str| -> Result<String, String> {
            registry
                .get(path)
                .cloned()
                .ok_or_else(|| "module not registered with kinn_set_module".to_string())
        };
        let (compiled, diags) = driver::compile_project(&entry, &src, &mut loader);
        let mode = compiled.as_ref().map(|c| c.mode).unwrap_or(Mode::S);
        let sources = compiled
            .as_ref()
            .map(|c| c.sources.clone())
            .unwrap_or_default();
        json_str(&diags_text(&diags, &sources, mode))
    })
}

/// The KINN version, encoded as `0x00_MM_mm_pp` (major, minor,
/// patch bytes). Derived from [`kinc::VERSION`] (P-035 single source
/// of truth): the numeric form cannot carry the `-dev` pre-release
/// tag, so hosts that can read strings should prefer
/// [`kinn_version_string`]; both report the same constant.
#[no_mangle]
pub extern "C" fn kinn_version() -> u32 {
    version_u32()
}

/// The full [`kinc::VERSION`] string (e.g. `"0.4.0-dev"`), packed in
/// the standard result protocol (4 length bytes + a JSON-quoted UTF-8
/// payload). Free with [`kinn_free`]. This is the version every
/// banner must print (P-035): the CLI constant, the wasm/FFI compile
/// banner and the Android bridge all report this exact string.
///
/// # Safety
/// The result pointer must be released with [`kinn_free`] using the
/// length stored in its first four bytes.
#[no_mangle]
pub extern "C" fn kinn_version_string() -> *mut u8 {
    ffi_entry(|| json_str(kinc::VERSION))
}

/// `"0.4.0-dev"` → `0x00_04_00_00`: the leading `major.minor.patch`
/// of [`kinc::VERSION`], any pre-release tag ignored (the string
/// export carries it).
fn version_u32() -> u32 {
    let core = kinc::VERSION.split('-').next().unwrap_or(kinc::VERSION);
    let mut parts = core.split('.');
    let major = parts.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    (major << 24) | (minor << 16) | ((patch & 0xff) << 8)
}

// ---------------------------------------------------------------------------
// Build targets (0.3.0) — same backends as `kinn build`
// ---------------------------------------------------------------------------

/// Files list as JSON (`[{"path":...,"content":...},...]`). Generated
/// artifacts are text-only through this bridge; binary assets are a CLI
/// concern (`kinn build` copies the project `assets/` directory).
fn files_json(files: &[OutputFile]) -> String {
    let mut out = String::from("[");
    for (i, f) in files.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"path\":{},\"content\":{}}}",
            json_str(&f.path),
            json_str(&f.as_text())
        ));
    }
    out.push(']');
    out
}

fn build_result_json(
    ok: bool,
    site: Option<&kinc::site::SiteModel>,
    files: &[OutputFile],
    diags: &[Diagnostic],
    sources: &HashMap<String, String>,
    mode: Mode,
) -> String {
    let (site_name, pages) = match site {
        Some(s) => (json_str(&s.name), s.pages.len().to_string()),
        None => (json_str(""), "0".to_string()),
    };
    format!(
        "{{\"ok\":{},\"site\":{},\"pages\":{},\"files\":{},\"diagnostics\":{},\"text\":{}}}",
        ok,
        site_name,
        pages,
        files_json(files),
        diags_json(diags),
        json_str(&diags_text(diags, sources, mode))
    )
}

/// Compile a project and generate the **web** distribution (same
/// backend as `kinn build --target web`).
///
/// JSON: `{"ok":bool,"site":str,"pages":n,"files":[{path,content}],
/// "diagnostics":[...],"text":"..."}`. `ok:false` carries compile
/// diagnostics or E3038 (nothing buildable for the target — no
/// `website` and no `app`, P-034).
///
/// # Safety
/// See [`kinn_check`].
#[no_mangle]
pub unsafe extern "C" fn kinn_build_web(src_ptr: *const u8, src_len: usize, entry_ptr: *const u8, entry_len: usize) -> *mut u8 {
    ffi_entry(|| {
        let src = take_string(src_ptr, src_len);
        let entry = if entry_len == 0 { "main.kin".to_string() } else { take_string(entry_ptr, entry_len) };
        let registry = modules().lock().unwrap().clone();
        let mut loader = |path: &str| -> Result<String, String> {
            registry.get(path).cloned().ok_or_else(|| "module not registered with kinn_set_module".to_string())
        };
        let (compiled, diags) = driver::compile_project(&entry, &src, &mut loader);
        let mode = compiled.as_ref().map(|c| c.mode).unwrap_or(Mode::S);
        let sources = compiled.as_ref().map(|c| c.sources.clone()).unwrap_or_default();
        match compiled {
            None => build_result_json(false, None, &[], &diags, &sources, mode),
            Some(c) => match c.site {
                Some(site) => {
                    let files = kinc::backend::web::generate(&site);
                    build_result_json(true, Some(&site), &files, &diags, &sources, mode)
                }
                None => match &c.app {
                    // 0.4.0 S6: dynamic MPA apps build for real; the
                    // honest E3071 scope gates (spa/forms/host-builtins)
                    // report inside `generate_app`.
                    Some(app) => {
                        let entry = if entry.is_empty() { "main.kin".to_string() } else { entry.clone() };
                        match kinc::backend::webapp::generate_app(app, &c.module, &entry) {
                            Ok(files) => {
                                build_result_json(true, None, &files, &diags, &sources, mode)
                            }
                            Err(d) => {
                                let mut ds = diags.clone();
                                ds.push(d);
                                build_result_json(false, None, &[], &ds, &sources, mode)
                            }
                        }
                    }
                    None => {
                        // P-034: console program — the honest positioned
                        // E3038 guard, attributed to the entry file so
                        // Studio's Problems panel can jump there.
                        let mut ds = diags.clone();
                        ds.push(
                            kinc::backend::no_buildable_declaration("web")
                                .in_file(entry.clone()),
                        );
                        build_result_json(false, None, &[], &ds, &sources, mode)
                    }
                },
            },
        }
    })
}

/// Compile a project and generate the **android** Gradle project
/// (same backend as `kinn build --target android`). The result is the
/// exported project — hosts must never report it as an APK.
///
/// JSON: same shape as [`kinn_build_web`].
///
/// # Safety
/// See [`kinn_check`].
#[no_mangle]
pub unsafe extern "C" fn kinn_build_android(src_ptr: *const u8, src_len: usize, entry_ptr: *const u8, entry_len: usize) -> *mut u8 {
    ffi_entry(|| {
        let src = take_string(src_ptr, src_len);
        let entry = if entry_len == 0 { "main.kin".to_string() } else { take_string(entry_ptr, entry_len) };
        let registry = modules().lock().unwrap().clone();
        let mut loader = |path: &str| -> Result<String, String> {
            registry.get(path).cloned().ok_or_else(|| "module not registered with kinn_set_module".to_string())
        };
        let (compiled, diags) = driver::compile_project(&entry, &src, &mut loader);
        let mode = compiled.as_ref().map(|c| c.mode).unwrap_or(Mode::S);
        let sources = compiled.as_ref().map(|c| c.sources.clone()).unwrap_or_default();
        match compiled {
            None => build_result_json(false, None, &[], &diags, &sources, mode),
            Some(c) => match c.site {
                Some(site) => {
                    let files = kinc::backend::android::generate(&site, &[]);
                    build_result_json(true, Some(&site), &files, &diags, &sources, mode)
                }
                None => {
                    let mut ds = diags.clone();
                    // E3070 (C.9): an app program never reaches android
                    // generation; console programs keep E3038 (P-034:
                    // android needs a `website` — apps are web-only).
                    match kinc::backend::android_gate(None, c.app.as_ref()) {
                        Err(d) => ds.push(d),
                        Ok(()) => ds.push(
                            kinc::backend::no_buildable_declaration("android")
                                .in_file(entry.clone()),
                        ),
                    }
                    build_result_json(false, None, &[], &ds, &sources, mode)
                }
            },
        }
    })
}

// ---------------------------------------------------------------------------
// Safe wrappers used by tests (and available to native hosts via rlib)
// ---------------------------------------------------------------------------

/// Safe wrapper around [`kinn_check`]: returns the JSON payload.
pub fn check_json(entry: &str, src: &str) -> String {
    unsafe {
        let ptr = kinn_check(src.as_ptr(), src.len(), entry.as_ptr(), entry.len());
        let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
        let json = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len)).into_owned();
        kinn_free(ptr, LEN_PREFIX + len);
        json
    }
}

/// Safe wrapper around [`kinn_run`]: returns the JSON payload.
pub fn run_json(entry: &str, src: &str) -> String {
    unsafe {
        let ptr = kinn_run(src.as_ptr(), src.len(), entry.as_ptr(), entry.len());
        let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
        let json = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len)).into_owned();
        kinn_free(ptr, LEN_PREFIX + len);
        json
    }
}

/// Safe wrapper around [`kinn_build_web`]: returns the JSON payload.
pub fn build_web_json(entry: &str, src: &str) -> String {
    unsafe {
        let ptr = kinn_build_web(src.as_ptr(), src.len(), entry.as_ptr(), entry.len());
        let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
        let json = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len)).into_owned();
        kinn_free(ptr, LEN_PREFIX + len);
        json
    }
}

/// Safe wrapper around [`kinn_build_android`]: returns the JSON payload.
pub fn build_android_json(entry: &str, src: &str) -> String {
    unsafe {
        let ptr = kinn_build_android(src.as_ptr(), src.len(), entry.as_ptr(), entry.len());
        let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
        let json = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len)).into_owned();
        kinn_free(ptr, LEN_PREFIX + len);
        json
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELLO: &str = "*mode = S;\nfunc main() { print(\"hi\"); }";

    #[test]
    fn version_is_derived_from_the_single_source_constant() {
        // P-035: kinc::VERSION is the single source of truth; the u32
        // and the string export must both derive from it.
        assert_eq!(kinc::VERSION, "0.4.0-dev");
        assert_eq!(kinn_version(), 0x00_04_00_00);
    }

    #[test]
    fn version_string_reports_the_full_constant() {
        // The string export carries the pre-release tag the u32
        // cannot; every banner must print this exact string.
        let ptr = unsafe { kinn_version_string() };
        let json = unsafe {
            let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
            let out = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len))
                .into_owned();
            kinn_free(ptr, LEN_PREFIX + len);
            out
        };
        assert_eq!(json, json_str(kinc::VERSION));
        assert_eq!(json, "\"0.4.0-dev\"");
    }

    #[test]
    fn check_ok_returns_clean_json() {
        let json = check_json("main.kin", HELLO);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("\"mode\":\"S\""), "{}", json);
        assert!(json.contains("\"diagnostics\":[]"), "{}", json);
    }

    #[test]
    fn check_reports_diagnostics_with_positions() {
        let json = check_json("main.kin", "func main() { fin x = 1; x = 2; }");
        assert!(json.contains("\"ok\":false"), "{}", json);
        assert!(json.contains("E3004"), "{}", json);
        assert!(json.contains("\"line\""), "{}", json);
        // JSON-escaped message contains the variable name
        assert!(json.contains("immutable"), "{}", json);
    }

    #[test]
    fn check_text_renders_the_caret_style_output() {
        // Single file: text uses render_project with the entry source.
        let json = unsafe {
            let ptr = kinn_check_text(HELLO.as_ptr(), HELLO.len(), std::ptr::null(), 0);
            let len = u32::from_le_bytes([*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)]) as usize;
            let out = String::from_utf8_lossy(std::slice::from_raw_parts(ptr.add(LEN_PREFIX), len)).into_owned();
            kinn_free(ptr, LEN_PREFIX + len);
            out
        };
        assert_eq!(json, "\"\""); // no diagnostics -> empty text
    }

    #[test]
    fn run_captures_stdout() {
        let json = run_json("main.kin", HELLO);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("\"exitCode\":0"), "{}", json);
        assert!(json.contains("\"stdout\":\"hi\\n\""), "{}", json);
    }

    #[test]
    fn run_reports_compile_errors() {
        let json = run_json("main.kin", "func main() { nope(1); }");
        assert!(json.contains("\"exitCode\":1"), "{}", json);
        assert!(json.contains("E3001"), "{}", json);
    }

    #[test]
    fn run_reports_runtime_errors_with_lines() {
        let json = run_json("main.kin", "func main() {\n    print(1 / 0);\n}");
        assert!(json.contains("\"exitCode\":3"), "{}", json);
        assert!(json.contains("E4001"), "{}", json);
        assert!(json.contains("\"line\":2"), "{}", json);
    }

    /// The module registry is process-global and Rust runs tests in
    /// parallel threads: a `kinn_clear_modules()` in one test used to be
    /// able to wipe a module another test had just registered (macOS CI
    /// flake, found on the first post-S2 push). Registry-touching tests
    /// hold this lock for their whole body.
    fn module_registry_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> =
            std::sync::OnceLock::new();
        LOCK
            .get_or_init(|| std::sync::Mutex::new(()))
            .lock()
            .unwrap_or_else(|p| p.into_inner())
    }

    #[test]
    fn modules_register_and_resolve() {
        let _modules = module_registry_lock();
        let math = "func add(a: int, b: int) -> int { return a + b; }".to_string();
        unsafe {
            kinn_set_module(
                "math.kin".as_ptr(),
                "math.kin".len(),
                math.as_ptr(),
                math.len(),
            );
        }
        let json = run_json(
            "main.kin",
            "import \"math.kin\" as math;\nfunc main() { print(math.add(2, 3)); }",
        );
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("\"stdout\":\"5\\n\""), "{}", json);
        kinn_clear_modules();
    }

    #[test]
    fn missing_module_is_an_e3017() {
        let _modules = module_registry_lock();
        kinn_clear_modules();
        let json = run_json(
            "main.kin",
            "import \"absent.kin\" as a;\nfunc main() { }",
        );
        assert!(json.contains("E3017"), "{}", json);
    }

    #[test]
    fn alloc_free_roundtrip() {
        unsafe {
            let ptr = kinn_alloc(16);
            for i in 0..16u8 {
                *ptr.add(i as usize) = i;
            }
            let slice = std::slice::from_raw_parts(ptr, 16);
            assert_eq!(slice[7], 7);
            kinn_free(ptr, 16);
        }
    }

    #[test]
    fn unicode_sources_survive_the_boundary() {
        let json = run_json(
            "main.kin",
            "*mode = S;\nfunc main() { print(\"héllo → 世界\"); }",
        );
        assert!(json.contains("héllo → 世界"), "{}", json);
    }

    #[test]
    fn run_supports_the_full_0_2_language() {
        let src = "func main() {\n    fin a = [1, 2, 3];\n    for x in a { print(x * 2); }\n    print(len(a) + abs(-4));\n    print(2 as float + 0.5);\n}";
        let json = run_json("main.kin", src);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("\"stdout\":\"2\\n4\\n6\\n7\\n2.5\\n\""), "{}", json);
    }

    // -- build targets (0.3.0) -----------------------------------------------

    const SITE_SRC: &str = r#"*mode = B;
website "MyWebsite" {
    page Home {
        title "Welcome"
        button "Go" open About
    }
    page About { text "about" }
}"#;

    #[test]
    fn build_web_generates_site_files() {
        let json = build_web_json("site.kin", SITE_SRC);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("\"site\":\"MyWebsite\""), "{}", json);
        assert!(json.contains("\"pages\":2"), "{}", json);
        assert!(json.contains("index.html"));
        assert!(json.contains("styles.css"));
        assert!(json.contains("<title>Welcome · MyWebsite</title>"));
    }

    #[test]
    fn build_android_returns_project_files_not_an_apk() {
        let json = build_android_json("site.kin", SITE_SRC);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("AndroidManifest.xml"));
        assert!(json.contains("MainActivity.kt"));
    }

    #[test]
    fn build_web_without_a_buildable_declaration_reports_e3038() {
        // P-034: a console program gets the honest positioned guard —
        // coded E3038, naming both buildable declarations (the wording
        // predated `app` builds), attributed to the entry file, with
        // the position every host renders. Never a leaked parser token.
        let json = build_web_json("main.kin", "func main() { print(1); }");
        assert!(json.contains("\"ok\":false"), "{}", json);
        assert!(json.contains("E3038"), "{}", json);
        assert!(json.contains("build web requires a `website` or `app` declaration"), "{}", json);
        assert!(json.contains("\"pages\":0"), "{}", json);
        // file attribution: the diagnostic names the entry file so
        // Studio's Problems panel can jump there (pre-P-034 it was "").
        let d_start = json.find("\"diagnostics\":[").expect("diagnostics present");
        let slice = &json[d_start..];
        assert!(slice.contains("\"file\":\"main.kin\""), "{}", slice);
        assert!(slice.contains("\"line\":1"), "{}", slice);
        assert!(slice.contains("\"col\":1"), "{}", slice);
        // no files are generated on the failure path
        assert!(json.contains("\"files\":[]"), "{}", json);
    }

    #[test]
    fn build_web_on_an_app_program_builds_the_dynamic_dist() {
        // P-034 regression: the guard is console-only — an `app`
        // program builds for real through the same FFI entry point.
        let json = build_web_json("app.kin", APP_SRC);
        assert!(json.contains("\"ok\":true"), "{}", json);
        assert!(json.contains("index.html"), "{}", json);
        assert!(json.contains("app.js"), "{}", json);
        assert!(json.contains("kinnrt.js"), "{}", json);
        assert!(!json.contains("E3038"), "{}", json);
    }

    #[test]
    fn build_android_on_a_console_program_keeps_the_website_guard() {
        // Android builds `website` programs only (apps are E3070), so
        // the console guard must not advertise `app` for that target.
        let json = build_android_json("main.kin", "func main() { print(1); }");
        assert!(json.contains("\"ok\":false"), "{}", json);
        assert!(json.contains("E3038"), "{}", json);
        assert!(json.contains("build android requires a `website` declaration"), "{}", json);
        assert!(json.contains("\"file\":\"main.kin\""), "{}", json);
    }

    const APP_SRC: &str = r#"app "A" {
    state { n: int = 0 }
    page Home {
        text str(n)
        button "B" { on click { n = 1; } }
    }
}"#;

    #[test]
    fn build_android_rejects_app_programs_with_e3070() {
        // C.9: no AppModel path reaches android generation.
        let json = build_android_json("app.kin", APP_SRC);
        assert!(json.contains("\"ok\":false"), "{}", json);
        assert!(json.contains("E3070"), "{}", json);
        assert!(!json.contains("MainActivity.kt"), "{}", json);
    }

    #[test]
    fn build_reports_compile_diagnostics() {
        let json = build_web_json("site.kin", "website \"S\" { page Home { button \"x\" open Missing } }");
        assert!(json.contains("\"ok\":false"), "{}", json);
        assert!(json.contains("E3032"), "{}", json);
    }
}