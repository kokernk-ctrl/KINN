//! Target backends (ADR-0018): pure generators from validated compiler
//! output to artifact files.
//!
//! A backend never invents semantics: the front end (parser + checker +
//! lowering) has already validated everything a backend receives, and a
//! backend that cannot express something rejects it instead of emitting
//! output that misrepresents the source.

pub mod android;
pub mod web;
pub mod webapp;
pub mod webkir;

use crate::appmodel::AppModel;
use crate::diagnostics::Diagnostic;
use crate::site::SiteModel;

/// The capability gate (C.9: "No model is ever fed to a backend that
/// did not declare support for it"). The android backend consumes a
/// `SiteModel` exactly as today — a dynamic `app` program (whose
/// `AppModel` exists after S4) must never silently pass through it as
/// if dynamic application support existed: it is rejected with
/// **E3070** before any generation runs. Static `website` programs
/// build exactly as before.
pub fn android_gate(
    site: Option<&SiteModel>,
    app: Option<&AppModel>,
) -> Result<(), Diagnostic> {
    if app.is_some() {
        let mut d = Diagnostic::error(
            "E3070",
            "the android target does not support `app` programs — dynamic applications are web-only in 0.4.0",
            1,
            1,
            0,
        );
        d.hint = Some(
            "declare a `website` for the android target; the dynamic app dist arrives on the web target with the later 0.4.0 steps"
                .to_string(),
        );
        return Err(d);
    }
    debug_assert!(
        site.is_some() || app.is_none(),
        "the gate rejects apps before generation; website programs always carry a site"
    );
    Ok(())
}

/// The no-buildable-declaration gate (P-034): a program that declares
/// neither a `website` nor an `app` has nothing the web target can
/// build, and a program without a `website` has nothing the android
/// target can build (an `app` program is rejected by [`android_gate`]
/// with E3070 before this guard is consulted). The condition is
/// position-free, so the diagnostic is positioned at 1:1 like E3070 —
/// it must never leak a parser token (the pre-P-034 CLI printed an
/// uncoded message and the FFI wording predated `app` builds, S6).
///
/// E3038 is the registered code for "build target used on a program
/// without a buildable declaration" (LANGUAGE_SPEC §C2); the same
/// constructor serves the CLI, the wasm FFI (Studio NEXT/classic) and
/// the JNI bridge, so every host shows the identical guard.
pub fn no_buildable_declaration(target: &str) -> Diagnostic {
    let (message, hint) = if target == "web" {
        (
            "build web requires a `website` or `app` declaration",
            "declare `website \"Name\" { page P { ... } }` for a static site or `app \"Name\" { ... }` for a dynamic app; console programs run with `kinn run`",
        )
    } else {
        (
            "build android requires a `website` declaration",
            "the android target builds static `website` programs; dynamic `app` programs are web-only (E3070)",
        )
    };
    let mut d = Diagnostic::error("E3038", message, 1, 1, 0);
    d.hint = Some(hint.to_string());
    d
}

/// One generated artifact: a path relative to the build output
/// directory plus its bytes (text files are UTF-8; binaries such as jar
/// files are possible).
#[derive(Debug, Clone, PartialEq)]
pub struct OutputFile {
    pub path: String,
    pub data: Vec<u8>,
}

impl OutputFile {
    pub fn text(path: &str, content: &str) -> OutputFile {
        OutputFile { path: path.to_string(), data: content.as_bytes().to_vec() }
    }

    /// Convenience for tests and hosts: the payload as UTF-8 text.
    pub fn as_text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.data)
    }
}

/// The build targets the toolchain ships, in UI order (CLI `kinn
/// targets`, Studio target pickers).
pub const TARGETS: [(&str, &str); 2] = [
    ("web", "a static website (HTML/CSS) from a `website` declaration"),
    (
        "android",
        "a native Android Gradle project (APK via a local SDK, CI, or export)",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_guard_names_both_buildable_declarations() {
        // P-034: the web target builds `website` AND (since S6) `app`
        // programs — the guard must say so, positioned at 1:1 like
        // E3070, with a hint, never a bare parser token.
        let d = no_buildable_declaration("web");
        assert_eq!(d.code, "E3038");
        assert!(d.is_error());
        assert_eq!(d.message, "build web requires a `website` or `app` declaration");
        assert_eq!((d.line, d.col, d.len), (1, 1, 0));
        let hint = d.hint.expect("the guard carries a hint");
        assert!(hint.contains("website"), "{}", hint);
        assert!(hint.contains("app"), "{}", hint);
        assert!(hint.contains("`kinn run`"), "{}", hint);
    }

    #[test]
    fn android_guard_names_the_website_only() {
        // Android builds `website` programs only (apps are E3070), so
        // the guard must not advertise `app` for that target.
        let d = no_buildable_declaration("android");
        assert_eq!(d.code, "E3038");
        assert_eq!(d.message, "build android requires a `website` declaration");
        assert!(!d.message.contains("`app` declaration"));
        let hint = d.hint.expect("the guard carries a hint");
        assert!(hint.contains("E3070"), "{}", hint);
    }

    #[test]
    fn guards_are_positioned_like_the_e3070_pattern() {
        // Both guards use the E3070 position convention for
        // position-free conditions: 1:1, len 0 (rendered as one caret).
        for target in ["web", "android"] {
            let d = no_buildable_declaration(target);
            assert_eq!((d.line, d.col, d.len), (1, 1, 0), "{}", target);
            assert!(d.hint.is_some());
        }
    }
}
