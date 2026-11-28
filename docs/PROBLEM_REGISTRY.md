# Problem Registry

Known bugs and limitations, tracked openly. Each entry has an ID, a
status, and where it is felt. Fixed entries move to the bottom with the
release that fixed them. This registry is the source for GitHub issues.

## Open

| ID | Area | Problem | Impact | Workaround |
| --- | --- | --- | --- | --- |
| P-004 | language | String interpolation deferred to 0.3 (ADR-0013) | concatenation + `as string` only | use `+` and casts |
| P-009 | checker | Unreachable-code warning (W3001) is per-block only; no cross-block control-flow graph | a few unreachable paths unreported | none |
| P-011 | lexer | Tabs count as one column; caret alignment can look off in tab-indented files | cosmetic in diagnostics | use spaces (editors insert spaces) |
| P-012 | infra | License undecided (ADR-0012) | external contributions blocked | owner decision pending |
| P-013 | language | No string-to-number casts (`"5" as int` rejected, E3025) | parse errors instead of conversion errors | 0.3 scope decision |
| P-014 | language | Selective/renamed exports unsupported; modules export **all** top-level functions and consts implicitly (value exports landed in 0.4.0 S1 / ADR-0028; the naming and hiding half stays open) | importers see every export; no `export` lists or rename syntax | pass values through functions; name consts so the implicit export is safe |
| P-015 | studio-android | Android app has no `tokens` command and no UI tests | parity gap with web Studio | use web Studio or CLI |
| P-016 | packaging | AppImage built via linuxdeploy is experimental until verified on a clean machine | may need distro-specific fixes | prefer the DEB or tarball |
| P-017 | android | On-device compiler verified by build + JNI symbol checks, **not yet on a physical device** | first device run may surface issues | CI artifacts exist for device testing |
| P-018 | backend-android | The CLI's **local** Gradle build provider is verified on the CI runner (ubuntu-latest ships Gradle+SDK: export → assembleDebug → APK, first 0.3.0 CI run) and the toolless path is tested deterministically; developer-configured SDK layouts (custom ANDROID_HOME/gradle wrappers) are untested | only the CI toolchain shape is proven | use Android Studio or CI for other setups |
| P-019 | backend-android | The CI-built backend APK is not yet installed/launched on a physical device (extends P-017) | runtime behavior on devices unconfirmed | install `kinn-android-backend-apk` artifact on a device |
| P-020 | backend-web | Site theming tokens (per-site CSS customization) are not in the grammar yet; the generated stylesheet is a single clean default | every generated site looks the same | edit the generated styles.css (it is plain CSS); tokens designed in ADR-0027, ship in 0.4.0 |
| P-021 | studio-android | No automated UI tests for the 0.3 build/preview flows (same gap as 0.2 UI) | regressions possible in app flows | CI builds the app; manual verification on device pending |
| P-022 | studio-web | The in-Studio preview is sandboxed and self-contained (inlined CSS/JS, postMessage navigation); `file://` hosting of the real dist differs slightly | preview ≈ but not == the exported dist | use Download .zip + a local server for exact rendering |
| P-023 | ffi | Binary artifacts cannot pass through the wasm/JNI build bridge (text files only); asset copying is CLI-only | Studio exports contain no binary assets | use `kinn build` locally for asset-bearing projects |
| P-024 | packaging | linux.yml/windows.yml still name artifacts and DEB control fields `0.2.0` while the release is 0.3.0 | stale artifact names mislead users | artifacts are content-correct; version fix scheduled for 0.4.0 S11 |
| P-025 | docs | Doc drift: SYNTAX.md documents only 0.1, COMPILER_ARCHITECTURE.md says "three crates" (workspace has five) and "native codegen (planned, 0.3)", CLI_DESIGN.md "Planned" list is stale | new contributors get an outdated picture | AUDIT_REPORT and README carry the accurate status; refresh scheduled for 0.4.0 S11 |
| P-026 | studio-web | Studio VFS and `.kinnproj` v1 are flat (name regex forbids `/`); the compiler/CLI accept subdirectory imports | 0.4 multi-folder projects (pages/, components/) cannot be edited in Studio yet | use flat imports (`components_nav.kin`) or the CLI; Vfs v2 scheduled 0.4.0 S10 |
| P-027 | studio-web | Preview has no runtime error/console forwarding and the CLI prints the no-website guard as a plain message while FFI emits code E3038 | runtime bugs invisible in Studio preview; diagnostic asymmetry across hosts | runtime error envelope + console forwarding designed in 0.4.0 (C.7/C.8 of DYNAMIC_WEB_ARCHITECTURE.md); E3038 alignment in S11 |
| P-030 | language/checker | **S3 is complete (2026-11-23, slice 5)**: every B.11 app semantic rule is implemented and frozen by tests — scope resolution, binding typing, `field`/`input bind` targets, `param()` (E3058), assignment rules (E3043/W3041), the param/store/B.10 builtins (E3066), component instantiation validation (E3040/E3041), the handler subset (E3045/E3046, W3040), computed cycles (E3044, with dependency-order typing), component recursion/depth (E3053/E3054), store keys (E3059), field kind matching (E3061), animations (E3047–E3050), `each` keys (W3042/W3043), unused state fields (W3044) and the beginner note N3040. **E3060 is registered but never fires**: the 0.4.0 state model (scalars/arrays-of-scalars only) makes every declared state field persistable — it becomes checkable with the structs/records decision (D2). **The only remaining app work is S4** (AppModel lowering + E3070), tracked by the roadmap, not by this registry | nothing: the S3 semantic surface is checked; dynamic builds remain S4+ work, reported honestly by the CLI | recorded honestly in LANGUAGE_SPEC §C2 slice-5 rulings; **param/store names recognized; context-restricted invocation enforced at S6** |
| P-036 | studio-next | **Identified 2026-11-29 (owner report on device; root cause verified in jsdom)**: the NEXT editor's caret-following (`ensureCaretVisible`) also runs on scroll-adjacent events (`touchend`, `selectionchange`), so every touch pan that scrolls the caret line off-screen is UNDONE at gesture end — the view snaps back to the caret. A 30–50-line file effectively "holds" only ~one viewport of lines (~23 at default settings) and scrolling down "pulls back up" (both owner symptoms, one root cause) | the editor is read-hostile beyond one viewport from the caret on touch devices; desktop (wheel) unaffected | tap the line you want to read (the caret moves there and the view follows); the find bar jumps and scrolls deliberately |

## Verification debts

| ID | Area | Debt |
| --- | --- | --- |
| V-001 | android | `kinn-android` builds for `aarch64-linux-android` (CI + local NDK build, JNI exports verified with llvm-nm), but no run on a physical device yet |
| V-002 | graphics | Zero graphics code exists (planned 0.5); no window/context verification yet |
| V-003 | packaging | NSIS installer and AppImage artifacts are produced by CI; manual installation has not been exercised by a human on Windows/a clean Linux desktop yet |

## Fixed

| ID | Release | Fix |
| --- | --- | --- |
| F-001 | 0.1.0 | Studio gutter collapsed line numbers (missing `white-space: pre`) — caught in visual QA |
| F-002 | 0.1.0 | Studio editor check mistook the `*` in `6 * 7` for a mode directive (E2110 false positive) — caught in QA, regression test added |
| F-003 | 0.1.0 | Desktop→mobile resize left all Studio panes visible; panes now rely on media queries only |
| F-004 | 0.1.0 | Kinrt VM tests initially lacked the `Const(Unit); Return` epilogue, exposing the E4999 guard — fixed before first commit |
| F-005 | 0.2.0 | P-001: parser stops at the first syntax error → statement-level recovery with sync points, E2099 cap, tests |
| F-006 | 0.2.0 | P-002: `while true` divergence not recognized → diverging-loop analysis (break-aware), tests |
| F-007 | 0.2.0 | P-003: KIR slots never reused → free-list allocator per function, slot-reuse test |
| F-008 | 0.2.0 | P-005: Studio files in-memory only → IndexedDB persistence with debounced autosave |
| F-009 | 0.2.0 | P-006/P-007: Studio check editor-grade, run disabled → real compiler via kinn.wasm (check + run + multi-file) |
| F-010 | 0.2.0 | P-008: no CI → four workflows (test matrix, Android sign+verify, Windows, Linux), all green on develop |
| F-011 | 0.2.0 | P-010 (0.1 boundary): for loops, arrays, casts, modules, stdlib natives all shipped in 0.2.0 |
| F-012 | 0.2.0 | Android MainActivity termPrint lost its color parameters during a rewrite — caught by the local gradle build, fixed before merge |
| F-013 | 0.4.0 | P-014 (value half): cross-module value exports did not exist — top-level `const` with qualified reads `m.NAME` shipped in S1 (ADR-0028); selective/renamed exports remain open under the narrowed P-014 |
| F-014 | 0.4.0 | S2 grammar findings, fixed before landing: (1) `each items as item` collided with the cast operator — `as` + identifier is now unambiguously the loop marker (cast types are keywords; casts in iterables need parens); (2) nested-brace recovery initially consumed a section's own `}` as the app's — all section/view/flat-block parsers now recover inside their own braces (regression tests); (3) the architecture doc's B.7 example used `when` inside a handler and capitalized type words — B.6/B.5 normative text (official statements, `if`) and the real lowercase types win; doc examples corrected with S2 |
| F-015 | 0.4.0 | S2 review finding: `app ""` (and whitespace-only names) pass `kinn check` silently — the parser accepts any string and no S2 rule validates the content. **Fixed in S3 slice 1**: new checker code **E3062** "the app name must not be empty", mirroring E3033 (trim check, positioned, hint, frozen by tests). Ruled out: reusing E3033 (registered as website-scoped, ADR-0011 frozen meanings) and folding into E3051/E3052 (frozen presence-rule meanings — placement/uniqueness, not content) |
| F-016 | 0.4.0 | CI findings exposed by the S1/S2 pushes, fixed in 77c3e6d. **Errata (2026-11-22): the fix's commit message claimed the S1/S2 commits "had never run on GitHub" — false.** Every push ran on GitHub (Actions API, verified 2026-11-22): S1 (6905f74, pushed 2026-11-21T21:49:13Z) triggered four workflows — ci success (run 44953504346), windows success (44953504318), android success (44953504410), linux **failure** (run 44953504257): linux.yml's DEB smoke test still asserted the pre-S1 four-line output of `examples/modules/main.kin` — S1's const-export line (`95`) was added to the example but the workflow golden was not updated. That red linux workflow went unnoticed through the S2 (699c43d, 23:09:47Z, run 44960409403), S2-review (711cb6e, 23:17:43Z, run 44961075439) and S3-plan (2cb7ebe, 23:18:49Z, run 44961164227) pushes — red from 21:49:13Z to the fix at 23:24:45Z (~1h35m). The macOS race in kinn-ffi's module-registry tests (`missing_module_is_an_e3017`'s `kinn_clear_modules()` could wipe the module `modules_register_and_resolve` had just registered, under Rust's parallel test threads) is intermittent and pre-existing — macOS passed on 6905f74/699c43d/711cb6e and **first failed on 2cb7ebe** (ci run 44961164278, job `rust tests (macos-latest)`). Fix verified green on all four workflows (linux 44961665490, android 44961665523, windows 44961665547, ci 44961665552): golden updated to five lines; registry-touching tests hold a test-only lock for their whole body. Commit messages are immutable history — this entry and the CHANGELOG errata are the correction of record; two standing rules added to AI_CONTEXT prevent recurrence (watch every workflow to green; update all goldens in the same commit) |
| F-017 | 0.4.0 | P-028: website diagnostics carried the wrong filename in multi-file programs. The pass-0 loop leaves `c.file` at the last project file before `check_website` runs, so every website diagnostic (E3030–E3036 incl. E3032's explicit `file` field, W3035–W3037) was attributed to the last imported module — an entry-file E3032 rendered under `lib.kin`. **Fixed**: the checker restores the entry path before `check_website`, mirroring the app path that S3 slice 1 already had; single-file programs are unchanged (the entry path is the only path). Multi-file regression test asserts file/line/col/len for E3032 and file/line for W3035; **no existing test froze the buggy attribution** (the only other multi-file website test asserts E3037, emitted inside the pass-0 loop itself with correct per-unit attribution). Authorized gate exception per the architect: the "website checking untouched" gate means no regressions, not no bug fixes. 0.3 web dist rebuilt byte-identical |
| F-018 | 0.4.0 | P-029: no diagnostic code existed for unknown app pages, duplicate app page names or duplicate component names. **Assigned in slice 2 per the architect ruling (2026-11-22)**: the free E3063–E3069 span, with **E3066–E3069 reserved**. **E3063** "unknown app page target" fires at every page-target position — `route "x" -> Missing`, `not_found Missing`, and `open <Page>` on buttons/links in page and component views (nested `when`/`otherwise`/`each`/`form` bodies included); app-scoped sibling of E3032, never reusing it (E3032 is website-scoped and frozen, ADR-0011); hint lists declared pages, and a target naming a component says "'X' is a component; routes target pages". **E3064** duplicate page name, case-insensitive (mirrors E3031 — slugs are lowercased). **E3065** duplicate component name, case-sensitive (identifier semantics, matching function names). Pages and components are **separate namespaces** — a page and a component may share a name (use-site position disambiguates); documented in B.11 + LANGUAGE_SPEC §C2. A MPA `not_found` rejected by E3057 is not further resolved (invalid declarations are not further checked). 12 new tests (10 checker + 2 CLI): every code positive + negative, positions and hints asserted |
| F-019 | 0.4.0 | ADR-0029 rename needed a diagnostic code: `let` → `fin` is intentionally breaking, so legacy sources must get a positioned migration hint, not a generic syntax error. **Assigned (2026-11-23)**: **E2017** — the first free parser code (0.1/0.2 own E2001–E2015 and E2099; 0.3 owns E2016 and E2030; the app grammar owns E2031–E2039, and E2016–E2029 stayed free between the 0.2 and 0.3 blocks). E2017 fires on the legacy declaration shape only (statement-position `let` immediately followed by an identifier); the declaration then parses as `fin` so each use reports exactly once (no cascade). Outside that pattern `let` is a plain identifier (word-stays-identifier gate). Registered in LANGUAGE_SPEC §C2 + §C1a; frozen by lexer/parser/checker/CLI tests; error corpus gains `examples/errors/legacy_let.kin`. The A2 backwards-compatibility clause is superseded for this keyword only (ADR-0029) |
| F-020 | 0.4.0 | P-032: the S5+S6 delivery report claimed the delivered `kinnrt.js` was 16,354 B ≤ the 16,384 B budget, but the checked-in file was the unminified 30,926 B readable source — the number described the dist bytes, not the delivered file. **Fixed**: `kinnrt.js` is now the checked-in minified artifact (16,351 B) regenerated deterministically from the readable `kinnrt.src.js` via the in-tree `js_minify`; gates: the `kinnrt_artifact_byte_identity` test (bless-style `KINNRT_WRITE=1` regeneration, plain CI runs fail on drift), the `kinnrt_dist_size_budget` test, and the dedicated `kinnrt-size-gate` CI job (checks the actual file: size, minification sanity) |

## P-031 (resolved 2026-11-25) — corrupted anchor selector in the Studio preview interceptor

**Symptom.** The preview's injected navigation interceptor called
`closest("aref]")` — an invalid selector that throws a DOMException on
every click inside a real browser, silently breaking in-preview
navigation for both static and dynamic builds. A regression test
*pinned the corrupted literal* while its DOM-validity guard only ran
under the node environment (where `document` is undefined and the
check is skipped), so the suite stayed green.

**Root cause.** A hand-edit corrupted the selector; the test was
written to match the corrupted state instead of the contract (the
comment even described `"aref]"` as the invalid example).

**Fix.** `a[href]` restored (studio/src/build/preview.ts); the pin now
asserts the valid literal and the validity guard runs in jsdom. Found
while wiring the S6 dynamic preview, which needs working navigation.

## P-032 (resolved 2026-11-27) — kinnrt.js size-budget claim did not match the delivered file

**Symptom.** The S5+S6 delivery report (commit 33c9eee) claimed
"kinnrt.js delivered size: 16,354 bytes <= 16,384 (hard budget,
tested)". GitHub verification showed the checked-in file
`compiler/crates/kinc/src/backend/kinnrt.js` is 30,926 bytes and is
NOT minified (full comments, spaces, long variable names). The claim
was therefore false for the file the project ships.

**Root cause.** The number was real for a different object: the
minifier (`js_minify` in webkir.rs, genuinely deterministic and
dependency-free) ran at dist-build time, and the 16,354 B described
the bytes each generated site embedded — not the repository file.
The delivery report conflated the two and asserted the budget was
met "as delivered". Compounding it, no gate checked the repo file
itself, and the prose around the number ("kinnrt.js delivered size")
invited exactly the wrong reading. This is a reporting-integrity
failure in the same family as F-016: a true fact attached to the
wrong object, presented as if the gate had been met.

**Fix.** The delivered file is now the artifact, and the artifact is
gated directly:

- `kinnrt.js` (checked in) is the **minified build artifact** —
  16,351 bytes, single line, no comments.
- The readable hand-written source moved to `kinnrt.src.js`
  (30,926 bytes, kept reviewable and diffable; it is never shipped).
- `js_minify` stays in-tree, dependency-free, and is now the
  *generator*: `kinnrt.js == js_minify(kinnrt.src.js)` is asserted
  byte-for-byte by `dist_tests::kinnrt_artifact_byte_identity`
  (bless-style — `KINNRT_WRITE=1 cargo test -p kinc kinnrt`
  regenerates; plain CI runs only assert and fail on drift).
- `dist_tests::kinnrt_dist_size_budget` asserts the checked-in
  artifact ≤ 16,384 B; the differential corpus (webkir_diff.rs)
  and the Studio e2e suites continue to execute these exact bytes.
- New dedicated CI job `kinnrt-size-gate` fails the build if the
  file exceeds 16,384 B, is not smaller than the source, still
  contains block comments, or spans many lines.

**Verification.** 494 Rust tests green (26 differential cases run
the artifact under Node); 177 Studio vitest tests green with the
real wasm backend (todo + error apps e2e through the dist bytes);
`node --check` on the artifact; 0.3 website dist rebuilt
SHA256-identical; artifact size measured with `wc -c` = 16,351 and
via the GitHub contents API after push.

| F-021 | 0.4.0 | **Found by S6 Phase C (2026-11-28), fixed in-tree**: the deterministic minifier's short-name pool could assign a JavaScript reserved word to a renamed declaration — single letters were exhausted by the new Anim functions and a parameter received `do`, producing a syntactically INVALID artifact (`function x(do){…}`). The assignment sites never validated reserved words because the pool never went past single letters before. **Fixed**: `js_name_map` skips the reserved-word set (`do`, `if`, `in`, `of` are inside the 1–2 character candidate space, the full set is filtered); verified by `node --check` on the regenerated artifact and the differential corpus executing it |
| F-022 | 0.4.0 | **Found by S6 Phase C (2026-11-28), fixed in-tree**: the webkir worklist type analysis PANICKED (`stack kind conflict`) on legitimate app code — a handler rebuilding an array via `var next: [string] = []; … next = next + [rows[i]]` widens the slot to `Array(Any)` (empty literals carry no element kind) while the state-param path carries `Array(Str)`; the merge asserted stack-kind equality. The assert was too strong for slot-derived kinds. **Fixed**: merges join element kinds monotonically (array-aware: `Array(Str) ⊔ Array(Any) = Array(Any)`, keeping the concat arm precise); only stack-HEIGHT mismatches panic (a real structural bug). Regression: `webdiff_app_concat_built_arrays_join_kinds` runs the handler through BOTH engines byte-identically. Known precision corner (documented in CHANGELOG): `Any`-widened array elements print with the untyped fallback — exact for strings/ints/bools, `2` not `2.0` for floats; unreachable for console programs (array `+` is app-only), unexercised by the corpus |
| F-023 | 0.4.0 | **Found by S7 (2026-11-28), fixed in-tree**: `kinn build --target web` printed "(N pages, MPA)" for SPA apps — the banner hardcoded the mode while the dist had switched to one document. **Fixed**: the banner reports `SPA`/`MPA` from the app model (cli test asserts both spellings) |
| F-024 | 0.4.0 | **Found by S8 (2026-11-28), fixed in-tree**: the generated animation shorthand dropped the KEYFRAMES NAME (`animation: 200ms ease-out both` — nothing animated) and emitted the delay as `10msms` (double unit). Both were string-formatting bugs in `trigger_rules`; tests now assert the exact shorthand `animation: kinn-<name>-in <dur>ms [<delay>ms] <easing> …` |
| F-025 | 0.4.0 | **Found by S7 (2026-11-28), fixed in-tree**: the deterministic minifier tokenized `...` as three dots, so the emitter treated the identifier after a spread as a PROPERTY (`.s` member access) and skipped its rename — `[...s].length` crashed at runtime with `s is not defined`. **Fixed**: `...` is one punct token (`k_len`'s `[...s]` is the only spread today; the differential corpus executes the regenerated artifact and caught it immediately) |
| F-026 | 0.4.0 | **P-034 (owner-found on device, 2026-11-29)**: the build guard for programs with nothing to build was host-local, uncoded in the CLI and stale in the FFI (the E3038 wording predated S6 `app` builds, and the diagnostic carried no file so Studio could not attribute it). **Fixed**: one shared constructor `kinc::backend::no_buildable_declaration(target)` — E3038, positioned 1:1 (E3070 pattern), target-aware (web: "build web requires a `website` or `app` declaration"; android: `website` only, apps stay E3070) — rendered by the CLI through the standard diagnostic renderer and by the FFI with entry-file attribution; the app-section E2001 (the confusing message the owner quoted — the statement-habit `;` at section level) now carries the removal hint. +9 Rust tests (workspace 515), 2 Studio tests rewritten; 0.3 website dist byte-identical; kinnrt.js untouched |
| F-027 | 0.4.0 | **P-035 (owner-found on device, 2026-11-29)**: the wasm/FFI compile banner reported "kinn 0.3.0" while the language is 0.4.0-dev — two hardcoded version sources (the CLI const and the FFI u32), and the u32 cannot carry a pre-release tag at all. **Fixed**: `kinc::VERSION = "0.4.0-dev"` is the single source of truth; the CLI constant references it, `kinn_version()` derives its u32 from it, the new `kinn_version_string()` FFI export carries the full string, the Studio wasm bridge prefers the string export (numeric fallback for older cached wasm) and the Android bridge gains `nVersionString` (JNI, with numeric fallback). Workspace Cargo version bumped to 0.4.0-dev; every test freezing "0.3.0" updated (CLI, wasm) |
| P-033 | 0.4.0 | **S7+S8 delivery (2026-11-28) — the router/animation split and its budget campaign**. The directive asked for "Router implementation in kinnrt.js" and "kinnrt.js still ≤ 16 KB"; after S6 Phase C the artifact sat at 16,370 B (14 B slack), so a full router could not fit. The honest resolution: kinnrt.js keeps the ROUTER CORE (route matching on manifest-compiled regexes, `param()` at K.h[23], `K.route`/`K.match`, the page swap shared with the MPA mount) while the document-specific URL adapter (history/hash writes, base recovery, popstate/hashchange, sessionStorage route save/restore, the click interceptor, title/aria truthing) is GENERATED into app.js behind K.onurl/K.onboot/K.onpage — the same per-app-code pattern as bindings/handlers. Paid for by: the store hydration layer moving to S9 (nothing could write `kinn:store:` keys; the manifest key stays), `same()` merging into identical `k_eq`, `k_len` → `[...s].length`, `K.out` → console.log, MPA-mount/showPage dedup, `;}` elimination + optional catch bindings in the minifier, `K.version` retiring. Result: **16,307 B (77 slack)**. Recorded deviations from the directive sketch: relative route paths ("item/:id", frozen S2 grammar), `open <Page>` navigates the canonical route with `:segs` → "" (values arrive with S9's navigate()), history mode assumes root-served or the base-recovery scan (hash mode is the portable fallback), Mode A `card { transform { … } }` syntax is not in the grammar (3D arrives via keyframe props; a resting pose = `to { rotate_y 25deg }` with fill-mode both), and the predefined set stays the nine S6 Phase C names |

## P-034 (resolved 2026-11-29) — the build-web guard for programs with nothing to build

**Symptom (owner, testing on device in Studio NEXT).** Building a
program that declares neither `website` nor `app` for the web target
was reported as a confusing E2001 ("expected an app section … but
found `;`") "pointing at an arbitrary token".

**Verified behavior on develop (a335c76) — the forensics.**
- CLI: an honest but *uncoded, unpositioned* plain message ("error:
  `X` declares no `website` and no `app`; the web target builds
  website or app declarations") — no stable code, no `-->` position,
  and out of line with every compile diagnostic.
- FFI (wasm for Studio NEXT/classic, JNI for the Android app): E3038
  with a *stale* message — "this program declares no `website`; build
  targets generate website declarations" — written before S6 made
  `app` programs buildable — and an *empty* `file` field, so Studio's
  Problems panel could not attribute or jump to it and the terminal
  rendered `[<empty>:1:1]`. P-027 had already registered this
  CLI/FFI asymmetry for the S11 pass; the owner's testing pulled it
  forward.
- The quoted E2001 is real but is the **app-grammar parse error for a
  `;` at app-section level** (the statement habit — `state { … };`):
  verified repro `app "X" { ; }` → "expected an app section
  (navigation, …, component) but found `;`". A pure console program
  cannot produce it on develop (it parses cleanly and reaches the
  guard — verified through both the CLI and `kinn_build_web`), so the
  on-device report is consistent with either a stale APK-bundled wasm
  or exactly that `;`-after-section shape. Both ends are now closed.

**Fix.** One shared constructor `kinc::backend::no_buildable_declaration(target)`
(P-034): E3038, positioned at 1:1 with a hint (the E3070 pattern),
target-aware — web: **"build web requires a `website` or `app`
declaration"** (the directive's exact wording); android: "build
android requires a `website` declaration" (apps stay E3070). The CLI
renders it through the standard diagnostic renderer (code, `-->`,
caret, hint) and exits 1 **before any backend runs** (no files, not
even the out dir). The FFI pushes the same diagnostic with
entry-file attribution, so Studio NEXT/classic and the Android bridge
show the identical guard and the Problems panel can jump to the file.
The app-section E2001 (the message the owner quoted) keeps firing for
the real syntax error but now carries the hint "app sections are not
statements — they are not separated by `;`; remove the semicolon"
when the offending token is `;`.

**Tests.** +9 Rust (3 backend-guard unit tests incl. the E3070
position convention, 2 parser tests for the `;` hint and its
non-`;` negative, a rewritten CLI console→web test asserting
code/message/position/hint/no-files/no-E2001, a new CLI
console→android guard test, an FFI console→web test asserting the
message + file/line/col + zero files, an FFI app→builds test, an FFI
console→android test) — workspace 515 green; 2 Studio wasm tests
rewritten (version, E3038 guard) — 191 green against the real wasm.
0.3 website dist rebuilt byte-identical (SHA256-equal);
`kinnrt.js` untouched (16,307 B).

## P-035 (resolved 2026-11-29) — version metadata: one source of truth

**Symptom (owner, on device).** The Studio NEXT compile banner said
"compiling X (kinn 0.3.0, wasm)…" while the Studio header says
0.4.0-next and the language is 0.4.0-dev; the CLI also printed
"kinn 0.3.0".

**Root cause.** Two hardcoded version sources — `const VERSION` in
the `kinn` binary and `0x00_03_00_00` in `kinn_ffi::kinn_version` —
plus a structural limit: the u32 encoding (`0x00_MM_mm_pp`) cannot
carry a pre-release tag, so even a correctly bumped u32 would report
"0.4.0" without the "-dev" and the two hosts could never fully agree.

**Fix.** `kinc::VERSION = "0.4.0-dev"` is the single source of truth
(the directive's ruling: the reported version must match the CLI's
version constant, and that constant is bumped). The CLI's `VERSION`
now references it (`kinn version` → "kinn 0.4.0-dev");
`kinn_version()` derives its u32 from the constant's leading
`major.minor.patch`; the new `kinn_version_string()` FFI export
carries the full string (pre-release tag included) in the standard
result protocol; the Studio wasm bridge prefers the string export
with a numeric fallback for older cached wasm builds; the Android
bridge gains the `nVersionString` JNI export (Kotlin keeps the
numeric fallback). The workspace Cargo version moved to 0.4.0-dev so
packaging metadata stops disagreeing too (the linux/windows/DEB
artifact names are the pre-registered P-024 and stay untouched).

**Tests.** Every test freezing "0.3.0" updated: the CLI version
golden, the FFI u32 assertion (now also asserting the derivation
against `kinc::VERSION`), a new FFI string-export test, and the
Studio wasm version test (now '0.4.0-dev' — only satisfiable through
the string export, since the numeric decode cannot produce the
suffix). Workspace 515 Rust + 191 Studio green.

## P-036 (open — identified and root-caused 2026-11-29) — the NEXT editor fights touch scrolling

**Symptom (owner, on device, Android).** "A 50-line or 30-line file
stops at ~23 lines — the editor only holds 23 lines" and "when I
scroll down and down, it pulls me back up."

**Root cause (verified in jsdom with mocked scroller geometry).**
`CodeEditor.updateCursor()` runs not only when the selection changes
but also after `touchend` (a fallback listener for the Ln/Col
indicator) and after `selectionchange` (which Android WebViews can
fire around scroll-driven caret-rect invalidation). It unconditionally
calls `ensureCaretVisible(caretLine)`, which scrolls the single
scroller back whenever the caret line is out of view. Every touch pan
that scrolls the caret off-screen is therefore **undone at gesture
end**: empirically, scrolling to 780 px and dispatching `touchend`
resets `scrollTop` to the caret line; scrolling to 600 px and
dispatching `selectionchange` resets it to 590 px (the caret line's
top). The user can never read more than ~one viewport past the caret,
which is exactly why a 30–50-line file "holds only ~23 lines" at
default settings (13 px font → 20 px lines → ~23 lines in a phone
editor pane). Both owner symptoms are one bug. The 0.4.1 browser E2E
passed because desktop wheel scrolling fires neither `touchend` nor
`selectionchange` — the gap is untestable without touch events.

**Proposed fix (not yet applied — this push is scoped to P-034/P-035
per the architect directive).** Make caret-following
selection-driven: run `ensureCaretVisible` only when the selection
actually changed since the last update (typing, taps, selection
handles, gotoLine/find), while `touchend`/`selectionchange` keep
updating only the Ln/Col indicator and the active-line highlight.
A regression test is straightforward with the same mocked-geometry
harness used for the verification above (scroll, `touchend`, assert
`scrollTop` is preserved).

**Workaround today.** Tap the line you want to read (the caret moves
there and the view follows), or use the find bar (jumpToMatch scrolls
deliberately).
