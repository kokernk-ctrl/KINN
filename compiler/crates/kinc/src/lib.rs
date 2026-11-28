//! kinc — the KINN compiler front end and KIR backend.
//!
//! Pipeline: [`lexer`] → [`parser`] → [`project`] (multi-file loading) →
//! [`checker`] → [`lower`], driven by [`driver`]. Diagnostics are produced
//! by [`diagnostics`]. The declarative `website` module lowers to a
//! target-independent [`site::SiteModel`]; the dynamic `app` module
//! lowers to the position-free [`appmodel::AppModel`] (the S4 lowering
//! product). Backend generators turn models into real artifacts (web,
//! android).

/// The Kin toolchain version every host reports (P-035 single source
/// of truth): the `kinn` CLI's `version` command, the wasm/FFI banner
/// in KINN Studio (NEXT and classic) and the Android bridge all print
/// this exact string. Bump it here and every host follows — no host
/// may hardcode its own copy.
///
/// `0.4.0-dev` — the 0.4.0 dynamic-web cycle (S1–S8 landed, S9–S11
/// open). The `-dev` suffix is part of the string; the numeric FFI
/// encoding (`kinn_ffi::kinn_version`) derives its major/minor/patch
/// bytes from the leading `major.minor.patch` of this constant.
pub const VERSION: &str = "0.4.0-dev";

pub mod appmodel;
pub mod ast;
pub mod backend;
pub mod checker;
pub mod consteval;
pub mod diagnostics;
pub mod driver;
pub mod lexer;
pub mod lower;
pub mod parser;
pub mod project;
pub mod site;
pub mod token;
