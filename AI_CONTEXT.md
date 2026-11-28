# AI Context

Status snapshot for AI assistants (and humans) working on KINN.
**Last updated: 2026-11-28, 0.4.0 S1–S8 complete: dynamic web
applications ship with SPA routing and declared animations — KIR→JS
codegen differentially tested byte-for-byte against the VM, the 16 KB
kinnrt.js reactive runtime (16,307 B ≤ 16,384: router core + the
compiler-generated URL adapter in app.js), the MPA AND single-document
SPA dists (CLI + wasm FFI, `param()` live, 404/deep-link/back-forward/
hash-fallback through the router), declared keyframes generating real
CSS with 3D transforms, and Studio preview/Problems/terminal
integration. `website` dists remain byte-identical; android stays
E3070.** Update this file after significant milestones. Keep it
between 500 and 900 words.

## What KINN is

An offline-first programming language (Kin) and development environment
(KINN Studio). No accounts, no cloud, no online-only compilation.
Android ARM64 ships real on-device compilation. The project rule that
matters most: never claim untested functionality works. Distinguish
implemented / experimental / planned / unsupported everywhere.

## Actual implementation status (0.3.0 + 0.4.0 S1–S6)

Everything from 0.2.0 is preserved (the full 0.2 suite keeps passing;
backwards compatibility is tested, including contextual keywords).

- **Dynamic web apps (0.4.0 S5+S6, complete)**: `app` programs build to
  a real MPA dist — semantic HTML skeleton per page, `styles.css`, the
  generated `app.js` (manifest + KIR-JS functions) and `kinnrt.js`
  (the checked-in **minified build artifact**, 16,351 B — regenerated
  deterministically from the readable `kinnrt.src.js` by
  the in-tree minifier; byte-identity + the 16,384 B budget are
  asserted by tests and a dedicated CI job; zero deps).
  The JS is translated from the same KIR the VM runs
  (`backend/webkir.rs`), type-directed by a worklist analysis seeded
  from the additive `FuncDef.param_kinds`/`ret_kind`; the differential
  corpus (examples, errors, modules, every ISA instruction, overflow
  and float-format edges, app handler/computed drivers) requires
  stdout + error lines byte-identical to `kinrt::run`, running the
  shipped minified runtime. kinnrt.js implements State/Flush/Binder/
  Lists/Events/Lifecycle/Hydrator/Store/Anim/Reporter: microtask
  batching over the S4 static dependency map, keyed list
  reconciliation, one delegated listener set per document,
  sessionStorage state transfer, and the C.7 postMessage envelopes
  (kinnRuntimeError/kinnConsole) Studio consumes into Problems and the
  terminal. Scope is honest: forms/fields and store
  builtins → E3071/S9 (`param()` is live since S7; SPA builds since
  S7). Since S7 the runtime also carries the router core (route
  matching on manifest regexes, `param()` through K.h[23], the page
  swap shared with the MPA mount) and app.js carries the generated URL
  adapter (history API / hash fallback, base recovery, popstate, the
  sessionStorage route save/restore, the [data-open] click
  interceptor, title + aria-current truthing) behind the public
  K.route/K.match/K.onurl/K.onboot/K.onpage surface; S8 generates the
  declared animations' CSS (@keyframes + five trigger rules, 3D
  transform chains, E3068/E3069 keep it compile-time data). The store
  hydration layer moved to S9 in the size campaign. `examples/web/todo_app.kin` is the runnable demo (also the
  Studio e2e test); `examples/errors/app_div_zero.kin` exercises the
  error path end to end.

- **Kin 0.2 language + compiler pipeline** (unchanged): modules,
  arrays, `for`, casts, natives; multi-error parser recovery;
  control-flow analysis; KIR with slot reuse; stack VM.
- **Multi-target architecture (ADR-0018)**: `kinc::backend` — backends
  are pure generators over the target-independent `SiteModel`
  (`kinc::site`); capability tables; diagnostics before generation.
  KIR + `kinrt` remain the execution path for console programs.
- **Web backend — complete vertical slice (ADR-0019/0020)**: the
  declarative `website "N" { page P { title/heading/text/button/link/
  image/divider } }` module (contextual keywords). `kinn build
  --target web` emits a real dist: semantic HTML5 per page
  (index.html = first page), one stylesheet, focus-management-only
  app.js, copied `assets/`. Compile-time accessibility (alt text,
  non-empty labels), generated-in landmarks/aria-current/skip link.
  JS-free by design; state/forms arrive in 0.4 and are not faked.
  Verified in a real browser (a11y tree + navigation).
- **Android backend (ADR-0021)**: `kinn build --target android`
  exports a complete Gradle project (AGP 8.5.2/Kotlin 1.9.24) with a
  generated native-UI `MainActivity.kt` — no WebView/AndroidX/
  permissions. Providers: local Gradle (honest degradation, P-018),
  remote CI (real APK: export → gradle assembleDebug → apksigner
  verify → artifact), export.
- **CLI `kinn` 0.4.0-dev**: `run`, `check`, `build --target web|android
  [--out]`, `targets`, `tokens`, `ast`, `kir`, `version`;
  `kinn.toml` manifests (strict minimal parser, ADR-0022). Site-only
  programs give run guidance instead of fake execution. The version
  constant is `kinc::VERSION` — the single source of truth the wasm
  banner and the Android bridge also report (P-035).
- **kinn-ffi**: adds `kinn_build_web`/`kinn_build_android` (same JSON
  shape) and `kinn_version_string`; programs with nothing to build get
  the shared positioned E3038 guard from `kinc::backend` (P-034);
  wasm rebuilt; panic-safe.
- **KINN Studio web 0.3.0**: Build Web button, `build`/`preview`
  terminal commands, preview panel (sandboxed iframe, inlined CSS/JS,
  postMessage navigation, page selector), Download .zip (store-only
  zip, `unzip`-validated), Export Android project zip.
- **KINN Studio NEXT (0.4, experimental)** — a second, isolated
  interface (`studio/next.html` + `studio/src/next/`; classic Studio
  untouched except one additive `Next` link; both entries ship in
  `dist/`). Terminal-first dark developer environment: top bar with
  live build pill, collapsible explorer + project info, editor tabs
  with modified dots, editor with current-line highlight + find bar,
  **multi-session terminal** (real compiler/VM/backends via the same
  wasm bridge through the headless `termcmd.ts` engine), problems with
  cross-file jump, output panel with real build artifacts, command
  palette (Ctrl+K, only working commands), settings (all applied),
  status bar; desktop resizable grid (editor/split/terminal modes) and
  a mobile drawer layout with visual-viewport keyboard handling.
  Architecture, limitations and rollback path:
  `docs/KINN_STUDIO_NEXT.md`. Shares `vfs`/`syntax`/`diagnostics`/
  `wasm`/`storage`/`build` with classic — no second parser/checker,
  no compiler changes, same .kinnproj + IndexedDB key.
- **KINN Studio Android app 0.4.0**: launcher is `NextActivity` — a
  WebView hosting the built NEXT bundle (APK assets `studio-web/`,
  served via `WebViewAssetLoader` on an https origin so IndexedDB/
  localStorage/WASM work; no INTERNET permission; compiler = the same
  `kinn.wasm`). `window.kinnAndroid` bridge (`studio/src/host.ts`,
  feature-detected, inert in browsers): SAF `saveFile` for exports,
  `openClassicStudio` to the native classic app; import completes the
  standard `<input type=file>` flow via `onShowFileChooser`. The
  classic native Studio 0.3 (JNI compiler, `MainActivity`) stays
  bundled as fallback (no longer the launcher). Gradle `copyStudioWeb`
  bundles `studio/dist` and fails the build when it is missing;
  `.github/workflows/android.yml` builds web+wasm+NDK and verifies APK
  contents (NEXT bundle, wasm, native lib, launchable activity).
- **CI**: 3-platform target smoke (web dist + android export checks),
  Studio tests with real wasm, Android Studio APK pipeline
  (sign+verify), **backend-apk job** (exports a Kin website, builds a
  real APK on the runner, verifies signature + zero permissions,
  uploads artifact), Windows/Linux packaging unchanged.

Test totals: **515 Rust tests** (341 kinc unit incl. app grammar,
const, website, the full app semantic surface, the AppModel lowering
suite and the shared build-guard constructor; 30
pipeline, 5 kinn-android, 52 CLI incl. 5 manifest, 20 ffi) and **191 Studio vitest
tests** (real-wasm incl. build targets, the version single-source and
the E3038 guard; 58 belong to Studio NEXT; 0.4.0 adds the Android host-bridge
suite, a spec-fake IndexedDB persistence regression suite, and a
preview-navigator selector regression). Examples carry `// expect:`
blocks; error examples declare codes; `examples/web/site.kin` is the
website example; `examples/web/tasks_app.kin` is the 0.4.0 app
grammar showcase (parses and checks — the full app semantic surface
is checked since S3 slice 5; build guards say what is not
implemented yet); `examples/modules/` demonstrates multi-file
projects with const exports (0.4.0 S1).

Planned, not implemented (do not pretend otherwise): KIR→JS + web
runtime (S5–S6 — handler/computed `FuncDef` emission waits for the
S6 manifest ABI; the AppModel carries names, association, ordering
and bodies), routing/forms/persistence (S7–S9),
package manager/registry (spec in MODULE_SYSTEM.md), native codegen
for console programs (0.4+), string interpolation (ADR-0013),
graphics (0.5), Android `tokens` command, on-device backend-APK
install (P-019), Studio desktop shell. An `app` program parses,
checks (all of S3) and lowers to `Compiled.app` (S4) but does not
build — the CLI says so (web: honest guard; android: E3070).

## Repository structure

```
compiler/                  Rust workspace (cargo test = 457 tests)
  crates/kinrt/            KIR instruction set, stack VM, disassembler
  crates/kinc/             lexer, parser, project, checker, lower,
                           site (SiteModel), appmodel (AppModel),
                           backend/{web,android}
  crates/kinn/             CLI binary (kinn) + kinn.toml manifest
  crates/kinn-ffi/         C-ABI bridge: check/run/build_web/build_android
  crates/kinn-android/     JNI glue for the app (only crate with a dep)
android/                   KINN Studio app (Kotlin, AGP 8.5.2, minSdk 26)
studio/                    KINN Studio web shell (npm test = 128 tests)
  src/build/               preview builder + store-only zip writer
  src/next/                Studio NEXT (experimental interface module)
  next.html                Studio NEXT entry (index.html stays classic)
examples/web/              declarative website example
.github/workflows/         ci, android (studio-app + backend-apk), windows, linux
docs/                      design documents; BACKEND_WEB/BACKEND_ANDROID/
                           MODULE_SYSTEM/MULTI_TARGET_ARCHITECTURE are new
```

## Known problems (see docs/PROBLEM_REGISTRY.md for all)

- P-018 local Android build provider untested on a real desktop SDK.
- P-019 backend APK not yet installed on a physical device.
- P-020 no per-site theming tokens yet (designed in ADR-0027, ships in 0.4.0).
- P-004 string interpolation deferred (ADR-0013). P-012 license.
  P-014 narrowed to selective/renamed exports (value exports landed
  as `const`, 0.4.0 S1 / ADR-0028).
- P-024 packaging CI still names 0.2.0 artifacts (linux/windows).
- P-025 doc drift (SYNTAX 0.1-only, COMPILER_ARCHITECTURE crate count, CLI_DESIGN plan).
- P-026 Studio VFS/.kinnproj are flat — blocks 0.4 multi-folder projects.
- P-027 preview lacks runtime error/console forwarding; CLI/FFI E3038 asymmetry.
- P-030 closed (2026-11-23, S3 complete + S4 landed): the whole
  B.11 app semantic surface IS checked — scope resolution, binding
  typing, `field`/`input bind` targets, `param()`/assignment rules,
  the param/store/B.10 builtins, component instantiation validation
  (E3040/E3041), the handler subset (E3045/E3046, W3040), computed
  cycles (E3044, dependency-order typing), component recursion/depth
  (E3053/E3054), stores/fields/animations (E3059/E3061,
  E3047–E3050, W3042–W3044, N3040) — and `app` programs lower to
  `Compiled.app` (S4 AppModel, determinism tested); android rejects
  apps with E3070. E3060 registered with no firing condition in the
  0.4.0 state model (see the §C2 slice-5 rulings). Page targets
  resolved since slice 2 (P-028/P-029 closed as F-017/F-018).
  Param/store context restriction enforced at S6.

## Current task and next milestone

0.3.0 is complete and committed (web vertical slice, Android backend,
Studio integration, package foundation, CI for real targets). Current:
**0.4.0 — Dynamic web applications (owner directive, 2026-11-22)**.
Phase 1–4 delivered as `docs/DYNAMIC_WEB_ARCHITECTURE.md` +
ADR-0023–0028. Part E: D1–D3/D6 by directive + silence clause; **D4
(`kinn serve`) and D5 (Playwright in CI) explicitly owner-confirmed
2026-11-22** — Playwright proposed to land with S6, mandatory at the
S11 browser gate; neither implemented yet. Phase 5 landed S1
(cross-module `const`, ADR-0028), S2 (`app` grammar E2031–E2039,
presence E3051/E3052, honest guards), the S2 review pass (B.0 = 79
words, E2002 `as` hint, B.4 fix) and the F-016 CI fix — errata
recorded: the S1/S2 commits DID run on GitHub (77c3e6d's message
claimed otherwise; linux was red ~1h35m from the S1 push, the macOS
race first failed at 2cb7ebe). **S3 slice 1 landed: app declaration
validation — E3062 (empty app name, F-015 closed), E3055–E3057
(route rules), E3042 (duplicate state/computed/prop names per
scope); registered in LANGUAGE_SPEC §C2; +21 tests, workspace 357
green, 0.3.0 web dist byte-identical, Studio 66/66; P-028 (website
diagnostic file attribution) and P-029 (no code for unknown app
pages / duplicate page names) surfaced in the audit. S3 slice 2
landed (P-028 fix + P-029 code assignment, architect ruling
2026-11-22): P-028 fixed as F-017 (website diagnostics name the
entry file in multi-file programs); E3063 (unknown app page target
at every page-target position), E3064 (duplicate page name,
case-insensitive), E3065 (duplicate component name, case-sensitive)
assigned from the free E3063–E3069 span, E3066–E3069 reserved;
pages and components are separate namespaces; registered in B.11 +
LANGUAGE_SPEC §C2; +12 tests (incl. the P-028 regression), workspace
370 green, 0.3.0 web dist byte-identical; P-030 registered for the
remaining unchecked app semantics. **Owner decision 2026-11-23
(ADR-0029): `let` was renamed to `fin`** (fin = final value;
`var`/`const` unchanged; codegen identical, 0.3 web dist
byte-identical). Intentionally breaking, no backward compatibility
for the keyword: legacy `let x = ...;` gets **E2017** ("`let` was
renamed to `fin`; use `fin`") then parses as `fin` (one diagnostic
per use, no cascade); `let` stays a legal identifier otherwise.
First free parser code (F-019). Repo fully migrated (examples,
tests, docs, Studio web + Android); workspace 380 green. **S3 slice
3 landed (audit approved 2026-11-23): scope resolution + binding
typing — E3066 (unknown name in the app scope, the E3001 sibling),
E3043 live (props/computed/event builtins read-only in handlers;
E3004 stays for `fin`/consts), E3058 (`param("…")` must name a
declared route parameter), W3041 (handler local shadows state),
`field`/`input bind` targets must be state keys, param/store/B.10
builtins registered by name and type (known limit: param/store names
recognized; context-restricted invocation enforced at S6), array
`+`/`+=` app-scope-only (B.7); B.3/B.4/B.5/B.6/B.10 errata; the
showcase's `due` state key added; +17 tests, workspace 397 green,
0.3.0 web dist byte-identical; P-030 narrowed.** **S3 slice 4 landed (2026-11-23):
component instantiation validation + the handler subset — E3040
(unknown component; hint lists declared components; a page name gets
the namespace note; qualified `alias.Name` is honestly E3040 until
module components exist), E3041 (prop signature at every
instantiation position: unknown, duplicate, mistyped,
missing-required props; defaults optional; exact types, no implicit
conversion), E3045 (`return` illegal in handlers), E3046 (one
handler per event name per element — the word after `on` is the
comparison unit, key filters do not disambiguate), W3040 (`while`
in a handler warns once per statement, nested control flow included;
legal, never fatal); E3067–E3069 stay reserved; +14 tests (11
checker + 3 CLI), workspace 411 green, 0.3.0 web dist
byte-identical, Studio 66/66 on fresh wasm; P-030 narrowed again.**
**S3 slice 5 landed (2026-11-23): app semantics COMPLETE — E3044
(computed cycles; computed values type in dependency order, the
slice-3 forward-reference poison replaced as scheduled), E3053/
E3054 (recursion; the B.3 32-level composition cap), E3059/E3061
(store keys; field kind/state type matching), E3047–E3050
(animation namespace, keyframe property whitelist, easing,
duration/delay as compile-time literals), W3042/W3043 (`each` key
guidance), W3044 (state field written but never read; index-assign
bases are writes), N3040 (beginner note, mode B); E3060 registered
with no firing condition in the 0.4.0 state model; +28 tests (25
checker + 3 CLI), workspace 439 green, 0.3.0 web dist
byte-identical; P-030 closed to S4 work.**
**S4 landed (2026-11-23): AppModel lowering + E3070 — `lower::app_model`
lowers the checked app into the position-free AppModel
(`crates/kinc/src/appmodel.rs`; `Compiled.app` carries it, raw AST
exposure gone): component templates with validated prop signatures,
the binding graph with exact static dependency sets (computed refs
resolved transitively, each-vars/component scopes shadow), handler
KIR function names `app:<owner>:<event>:<n>` with association,
ordering and position-free bodies (source lines retained for C.7),
route table with `:param` lists, animation table with concrete
durations/easings, store keys; determinism tested. Honest boundary:
handler/computed `FuncDef` emission waits for the S6 manifest ABI.
E3070 gates the android target in the backend, CLI and FFI — no
AppModel path reaches android generation; static website builds
untouched. +18 tests (13 appmodel + 2 pipeline + 2 CLI + 1 FFI),
workspace 457 green, 0.3.0 web dist byte-identical.**
**Studio NEXT landed (2026-11-24, experimental): the terminal-first
interface redesign as an isolated module — `studio/next.html` +
`studio/src/next/` (state/settings/termcmd/palette/layout + 11 UI
components, own next.css); classic Studio unchanged except one
additive `Next` link; both Vite entries ship in dist/. The terminal
engine drives the real wasm compiler/VM/backends; new tests cover the
headless engine (fake sink) and the engine against real kinn.wasm;
compiler untouched, 0.3.0 web dist byte-identical, same project
format.**
Next: **S5 — KIR→JS codegen with the differential harness;
Playwright-with-S6 APPROVED.**
Carry-overs: string casts/interpolation decision, native codegen
spike, structs/records ADR (D2 stays out of 0.4.0).

## Standing rules

- **A push is not done until every triggered workflow has been watched
to green.** Report the run IDs together with the final SHA; no success
claim before GitHub confirms. (Added 2026-11-22 after the F-016
errata: a red linux workflow went unnoticed for ~1h35 across four
pushes.)
- **Any commit that changes observable behavior updates all golden
assertions in the same commit**, including the packaging smoke tests
(linux DEB, windows, android). S1's example change without the
linux.yml golden update was exactly this miss.
- **Credentials come from the environment, never from chat**;
environment injection is preferred. When the sandbox cannot persist
env between calls, a transient 0600 file OUTSIDE the repo — sourced
without echoing and deleted at session end — is acceptable, and its
use must be disclosed. Never in the repo, git config, remote URLs,
or logs. If a token is pasted into a conversation anyway: use it at
most once for the requested operation, and the owner revokes it
immediately after the push. A pasted token is a compromised token.
(Amended 2026-11-22, architect ruling: the transient-file exception
replaces the previous no-files-at-all wording; the earlier PAT was
revoked after chat exposure.)

## Conventions

- Commits: `feat(scope):`, `fix(scope):`, `docs:`, `chore:`,
  conventional. Branches: `develop` (work) → `main` (release merge).
- Rust: edition 2021, zero deps in the core; kinn-android is the only
  crate with a dependency (jni, ADR-0014).
- Diagnostics carry stable codes (E1xxx lexer, E2xxx parser, E3xxx
  semantic, E4xxx runtime, E5xxx FFI, W/N warnings/notes) — 0.3 codes
  in LANGUAGE_SPEC §B2.
- Every example doubles as a test; broken examples declare their
  expected error code. Generated dists are deterministic (tested).
- Build artifacts (`compiler/target`, `studio/node_modules`,
  `studio/dist`, `studio/public/kinn.wasm`, `android/.gradle`,
  `android/app/build`, `android/local.properties`,
  `android/app/src/main/jniLibs`, per-project `build/`) are
  gitignored. Never commit secrets; SECURITY.md describes token and
  signing hygiene.

## Most relevant documents

- docs/LANGUAGE_SPEC_0.1.md — normative grammar incl. §B1/B2 (0.3)
- docs/MULTI_TARGET_ARCHITECTURE.md — backend architecture + gap analysis
- docs/BACKEND_WEB.md / docs/BACKEND_ANDROID.md — target contracts
- docs/MODULE_SYSTEM.md — ecosystem layering
- docs/KINN_STUDIO.md — Studio features and limits
- AUDIT_REPORT.md — verified / partial / planned / broken
