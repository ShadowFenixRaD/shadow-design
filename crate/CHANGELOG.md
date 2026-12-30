# Changelog — Shadow Design

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## v1.0.0-alpha.3 — 2026-12-30

> **⚠️ PRERELEASE**: `1.0.0-alpha.3` previews the upcoming stable **v1.0 API stabilization**. This is an alpha: crates.io will **not** treat it as the latest stable release, consumers must opt in explicitly (e.g. `shadow-design = "1.0.0-alpha.3"`), and breaking API changes should be expected before `1.0.0` final. Pin exact versions until then.
>
> **Note:** the `1.0.0-alpha.2` crates were published on 2026-12-30 with a version bump only (#335) and **no changelog entry of their own**. This `1.0.0-alpha.3` release supersedes alpha.2; the list below covers **everything merged since the v1.0.0-alpha.1 tag** (2026-12-29), including the alpha.2 bump.

This pre-release consolidates 25 merged pull requests plus 2 direct CI commits landed on `main` since v1.0.0-alpha.1, and bumps every workspace crate — including the new `shadow-charts` (#324) — to **1.0.0-alpha.3**. Headlines:

- **New `shadow-charts` crate** extracted from the facade behind a feature gate (#324), alongside the repo-wide feature-separation pass into domain umbrellas with SCSS bundles and editor-converter gating (#342) and the multi-crate integration policy for the facade (#321).
- **Documentation wave**: full READMEs for every crate (#340), a 5-track mdBook wiki skeleton with `catalog.json` SSOT + drift gate and a generated component-reference pilot (#341).
- **Accessibility & reactivity**: strict APG roving tabindex for TreeView (#331) with tab-stop fallbacks (#337, #329), regression coverage for prop-change reactivity in Stepper/Accordion/Breadcrumbs (#327), and the feature-gating regression chain (#345, #348, #350).
- **Hygiene**: repo hygiene P0s (#323), clippy `-D warnings` cleanups (#339, #350), and docs CI migrated off the untested Forgejo workflow onto GitHub Actions (direct commits [`427fc54`](https://source.shadowfenix.net/development/shadow-design/commit/427fc54de46a8c0ea34df08141c67ea61bd160eb), [`adc0e21`](https://source.shadowfenix.net/development/shadow-design/commit/adc0e2133f5c1287b8493cd96d2440aff13926ae)).

This entry lands via release PR #351; per house convention the release PR itself is not listed below.

### Added
- feat(features): multi-crate integration policy for the facade crate ([#321](https://source.shadowfenix.net/development/shadow-design/pulls/321))
- Extract chart module into shadow-charts crate (feature-gated in facade) ([#324](https://source.shadowfenix.net/development/shadow-design/pulls/324))
- feat(editor): restore locale table-label seeding for InsertTable (#303) ([#328](https://source.shadowfenix.net/development/shadow-design/pulls/328))
- [a11y] TreeView: strict roving tabindex + full APG arrow pattern ([#331](https://source.shadowfenix.net/development/shadow-design/pulls/331))
- feat(features): repo-wide feature separation — domain umbrellas, SCSS bundles, editor converter gating (W1/W2/W3) ([#342](https://source.shadowfenix.net/development/shadow-design/pulls/342))

### Fixed
- fix(showcase): replace redundant closure in canvas.rs with MinimapConfig::default fn path ([#319](https://source.shadowfenix.net/development/shadow-design/pulls/319))
- refactor(nav_link): disclosure chevron button as sibling of `<a>` (no interactive-in-interactive nesting) ([#322](https://source.shadowfenix.net/development/shadow-design/pulls/322))
- fix(roving): remove stale registry entries on dynamic value prop change (#301) ([#329](https://source.shadowfenix.net/development/shadow-design/pulls/329))
- fix(table): rename internal primitives module to resolve ambiguous_glob_reexports on main ([#330](https://source.shadowfenix.net/development/shadow-design/pulls/330))
- fix(deps): re-pin gloo-timers to 0.3 across crate+hooks+editor and block Renovate auto-bump ([#334](https://source.shadowfenix.net/development/shadow-design/pulls/334))
- fix(tree): TreeView tab-stop fallback for non-rendered selection ([#337](https://source.shadowfenix.net/development/shadow-design/pulls/337))
- fix(editor): cfg-gate MAX_NESTING_DEPTH to its gated consumers (issue #344) ([#345](https://source.shadowfenix.net/development/shadow-design/pulls/345))
- fix(lib): gate mod roving on its consumers' umbrellas (issue #347) ([#348](https://source.shadowfenix.net/development/shadow-design/pulls/348))
- fix: workspace clippy residuals — charts/editor test lints + listener_task shim gate (issue #349) ([#350](https://source.shadowfenix.net/development/shadow-design/pulls/350))

### Documentation
- docs(showcase): fix stale "404 fallback icon" sentence in icons page (#293) ([#320](https://source.shadowfenix.net/development/shadow-design/pulls/320))
- docs: full READMEs for every crate — set map, feature matrix, theming contract (issue #315) ([#340](https://source.shadowfenix.net/development/shadow-design/pulls/340))
- feat(docs): 5-track mdBook wiki skeleton, catalog.json SSOT + drift gate, generated component-reference pilot ([#341](https://source.shadowfenix.net/development/shadow-design/pulls/341))

### Testing
- fix(tests): make spoiler toggle test hermetic and order-independent ([#326](https://source.shadowfenix.net/development/shadow-design/pulls/326))
- test: regression tests for runtime prop-change reactivity in Stepper/Accordion/Breadcrumbs (#307) ([#327](https://source.shadowfenix.net/development/shadow-design/pulls/327))
- test(charts): regression tests for #104 chart scale/interpolation fixes ([#338](https://source.shadowfenix.net/development/shadow-design/pulls/338))
- test(shadow-design): gate issue92/issue114 tests behind a11y feature ([#346](https://source.shadowfenix.net/development/shadow-design/pulls/346))

### Hygiene & Release
- release: bump shadow-canvas and shadow-graph to 1.0.0-alpha.1 ([#312](https://source.shadowfenix.net/development/shadow-design/pulls/312))
- hygiene: repo hygiene P0s — shrink AGENTS.md (dedupe x8), licenses, CHANGELOG backfill, version drift, a11y upward-dep removal, docs.rs metadata ([#323](https://source.shadowfenix.net/development/shadow-design/pulls/323))
- chore(release): bump workspace versions to 1.0.0-alpha.2 ([#335](https://source.shadowfenix.net/development/shadow-design/pulls/335))
- [hygiene] clippy -D warnings cleanup + stale doc paths + version mentions (Closes #336) ([#339](https://source.shadowfenix.net/development/shadow-design/pulls/339))
- chore(ci): remove untested docs workflow — direct commit to `main` ([`427fc54`](https://source.shadowfenix.net/development/shadow-design/commit/427fc54de46a8c0ea34df08141c67ea61bd160eb))
- ci: migrate docs pipeline to GitHub Actions — direct commit to `main` ([`adc0e21`](https://source.shadowfenix.net/development/shadow-design/commit/adc0e2133f5c1287b8493cd96d2440aff13926ae))

---

## Unreleased

### Added

- **Multi-crate integration policy (issue #313)**: new manual opt-in features
  `canvas` and `graph` gate optional dependencies on the extracted
  `shadow-canvas` / `shadow-graph` crates. Both are re-exported from the facade
  (`shadow_design::canvas`, `shadow_design::graph`) and folded into the prelude.
  They are deliberately **not** part of `default`/`all`, so zero-config builds
  compile neither crate and it does not appear in the dependency tree. The
  `graph` feature forwards the `canvas` feature, keeping exactly one optional-dep
  edge from this crate to `shadow-canvas` (single-edge ruling).
- Canonical feature aliases: `editor` (alias of `rich_text`) and `icons`
  (alias of `icon`). Both old names keep working unchanged.
- **Domain umbrella features (issue #316 W1)**: `forms`, `overlays`,
  `navigation`, `feedback_status` (+ kebab), `data_display` (+ kebab),
  `content_media` (+ kebab), extended `layout_primitives`, and `interaction`
  now gate whole component domains. `all` composes the umbrellas.
- **Foundations-only SCSS bundle (issue #316 W2)**: new `CORE_STYLES` asset
  (`scss/_core.scss`) ships tokens/reset/utilities/theme presets without any
  component rules (≈ 305 KB raw / ≈ 30 KB gzip measured, vs the ≈ 573 KB /
  ≈ 58 KB gzip monolith). Link it *instead of* `STYLES` for token-only apps;
  rationale and measurements in `docs/scss-partials.md`.
- **Optional converter engines in `shadow-editor` (issue #316 W3)**: new
  `html` and `markdown` features gate the `html5ever` / `pulldown-cmark`
  import pipelines. Both are default-on, so the facade `rich_text` feature
  (which forwards both) and all existing manifests keep their exact behavior.

### Changed

- **Deprecated per-module component features become umbrella aliases
  (issue #316 W1)**: every historical per-module feature name (e.g. `input`,
  `modal`, `tabs`) survives as a deprecated alias forwarding to its domain
  umbrella, so old manifests keep compiling — as supersets of the previous
  closure when the audit table had stale edges. Zero-config default behavior
  is unchanged.
- **`rich_text` converter gating (issue #316 W3)**: `rich_text` now forwards
  `shadow-editor/html` + `shadow-editor/markdown` explicitly; the editor's
  dependency edges were inverted (`Selection` ↔ markdown bridge behind
  `markdown`; URL policy shared via `util` instead of `convert::sanitize`) so
  `--no-default-features` builds of `shadow-editor` no longer compile either
  engine.

- **Foundation features are now real, default-on features**: `a11y`, `hooks`,
  and `tokens` each gate their extracted-crate dependency (`shadow-a11y`,
  `shadow-hooks`, `shadow-tokens`). Component features forward the foundations
  they actually use (verified by an internal source audit), so building with
  `--no-default-features` plus selected components yields exactly the required
  dependency closure. `theme` now forwards `tokens`; `rich_text` forwards
  `a11y` (its locale bridge needs it); `serde` uses weak-dep forwarding
  (`shadow-a11y?/serde`, `shadow-tokens?/serde`) so it no longer forces the
  foundation crates on its own. Fully non-breaking: default builds behave
  exactly as before.

- **Crate extraction: `shadow-charts`** (#314): the chart suite (`chart/`, ~3.4k LOC) moved into a new workspace member and published crate `shadow-charts` v1.0.0-alpha.2 (unified versioning). It depends only on `dioxus`, `shadow-a11y` (localized strings via `use_locale`) and `shadow-hooks` (shared controllable-signal util) — never on the facade.
  - The facade keeps `shadow_design::chart::*` as a re-export shim; all historical feature names (`charts`, `chart_core`, `chart_primitives`, `chart_area`, …) forward to the new crate one-to-one.
  - **Breaking for default builds**: per the multi-crate integration policy (#313), the chart features are no longer part of `default = ["all"]`. Consumers rendering charts must add the `"charts"` umbrella (or individual `chart_*`) feature.
  - The chart stylesheet moved with the crate: load `shadow_design::CHART_STYLES` (re-export of `shadow_charts::STYLES`) next to `shadow_design::STYLES` when rendering charts. `--sd-*` token consumption is unchanged.

---

## v1.0.0-alpha.1 — 2026-12-29

> **⚠️ PRERELEASE**: `1.0.0-alpha.1` previews the upcoming stable **v1.0 API stabilization**. This is an alpha: crates.io will **not** treat it as the latest stable release, consumers must opt in explicitly (e.g. `shadow-design = "1.0.0-alpha.1"`), and breaking API changes should be expected before `1.0.0` final. Pin exact versions until then.

This pre-release consolidates 98 merged pull requests (#65–#310) since v0.7.0 into a unified workspace version. All eight publishable crates — `shadow-design`, `shadow-a11y`, `shadow-tokens`, `shadow-hooks`, `shadow-icons`, `shadow-editor`, `shadow-canvas` and `shadow-graph` — are published on crates.io at this same version (#312). Headlines:

- **New `shadow-canvas` + `shadow-graph` crates** deliver the full Unfold node-widget set — function, struct, enum, impl, call, let/variable, loop, if/else, match, guard-condition, closure, container, project-view-tree, panic/exit/merge-point markers, opaque fallback nodes — with typed ports, connection constraints, and a deterministic layered layout engine.
- **Canvas UX**: marquee selection with multi-select, optional minimap overview, node context menus with consumer-supplied actions, reusable edge labels for arcs and cables, and a diagnostics overlay on Unfold nodes.
- **Crate split into `shadow-a11y`, `shadow-tokens`, `shadow-hooks`** extracts the foundation layers (hardened JS-string escaping, design tokens, shared hooks) out of the main crate so consumers can adopt them independently.
- **Command layer wired into the live editor** (`DocStore::apply`) plus a consolidated rich-text/WYSIWYG overhaul.
- **Large accessibility pass**: hardened `js_string` escaping across hooks and canvas port ids, keyboard + ARIA coverage for all overlay/structure components.
- **i18n completion**: hardcoded EN/IT strings now routed through `Locale`.
- **Icon dispatch overhaul**: full 98-kind dispatch tables, Phosphor routing, coherent feature gating, and closure of the 13-concept `IconKind` gap.
- **December audit/bug-hunt waves**: three consolidated bug waves (issue #90/#94/#98 clusters, the 98-issue audit close-out, and panic-guard sweeps) removed hundreds of component defects.

### Added
- **External icon pack integrations (`icon`)**: teams can now plug external icon libraries into the `shadow-icons` pack abstraction instead of being limited to built-in packs (#63). (#65)
- **Issue-resolution & renovate batch**: SCSS utility/card polish, `shadow-icons` docs and API touch-ups, and new compatibility, complex-tooling, list and rich-text tests resolving open audit issues alongside dependency updates. (#75)
- **Theming fixes batch**: theme preset and theme engine corrections with updated `THEMING.md` docs and showcase theme-builder improvements. (#76)
- **New crate `shadow-canvas`**: canvas core with pan/zoom viewport, hit-testing, and arc-routing connection engine — the rendering foundation for node editors built on Shadow Design. (#141)
- **Port, arc & connector components**: render primitives for typed ports and routed connections (arcs and cables), letting consumers compose custom node graphs from validated building blocks. (#143)
- **Unfold node cards**: function, struct, enum, impl and call node widgets render the core Unfold program constructs as first-class canvas nodes. (#144)
- **New crate `shadow-graph`**: pure graph model, deterministic layered layout engine, and canvas bridge (D14) — layout logic stays renderer-independent and unit-testable. (#145)
- **Unfold canvas foundation**: consolidation of `shadow-canvas` + `shadow-graph` into a working Unfold node visualization stack (Refs #125–#134). (#146)
- **Interactive showcase demos**: live demos for every shadow-canvas branch feature (canvas, ports, arcs, cables, node cards, graph layout) so consumers can explore the API before adopting it. (#175)
- **SCSS rules for emitted BEM classes** (`shadow-canvas`): all BEM classes now have matching style definitions instead of rendering unstyled (#190). (#213)
- **Canvas children slot**: reusable canvas surface accepts arbitrary children, exercised on the showcase canvas demo (#191). (#214)
- **Graph-layout demo expansion**: cascade removal, adjacency queries and all NodeKinds covered in the interactive graph demo (#193). (#215)
- **Reusable edge label component**: legible labels for arcs and cables on both render paths (#206). (#216)
- **Optional minimap overview inset**: large graphs stay navigable via a corner minimap that can be enabled per-canvas (#202). (#217)
- **Marquee selection tool**: drag-to-select with full multi-select support, registry-tracked listeners and clean detach when disabled (#205). (#219)
- **Typed ports & connection constraints** (`shadow-graph`): ports carry types and rules decide which connections are legal, so invalid graphs cannot be constructed (#187). (#220)
- **Function exit marker widget**: explicit return/exit points on Unfold function nodes (#197). (#221)
- **Panic marker widget**: unreachable/panic branches visualized on control-flow graphs (#198). (#222)
- **Fallback merge point widget**: converging control-flow paths get explicit merge markers (#199). (#223)
- **If/else branch block widget**: conditional branching rendered as an addressable block with per-arm ports (#194). (#224)
- **File/module container widget**: group nodes by file or module with collapsible state (#200). (#225)
- **Project view tree panel widget**: generic hierarchical project browser for graph workspaces (#201). (#226)
- **Flow editor adopts typed ports**: the showcase flow editor enforces connection constraints end-to-end (#188). (#227)
- **Node context menu**: right-click menus on canvas nodes driven by consumer-supplied actions (#204). (#228)
- **Loop block widget with state ports**: loops model iteration state explicitly on the graph (#195). (#229)
- **Let/variable node widget**: bindings and assignments as first-class graph nodes (#196). (#230)
- **Node inspector panel**: inspect and edit selected nodes through optional consumer-provided edit slots (#203). (#231)
- **Canvas & graph design tokens** (`theme`): canvas and graph surfaces use design-system tokens instead of hardcoded values, so theming stays consistent (#207). (#232)
- **Light Scheme toggle in showcase header**: switch between light and dark schemes directly from the demo shell (#240). (#247)
- **Unfold guard condition node**: guard predicates render on branch arms of control-flow graphs (#136). (#257)
- **IconKind gap closed**: 13 missing icon concepts added, bringing coverage to full parity with common UI needs (#89). (#258)
- **Unfold closure block**: closures render with capture arcs, move indicators and kind chips (#138). (#259)
- **Live `js_string` escaping demo** (showcase): canvas port ids demonstrate safe JS interpolation end-to-end. (#266)
- **Unfold match block widget**: exhaustive match rendering with rows, guard slots and compiler-required arms (#135). (#273)
- **i18n Locale routing**: previously hardcoded EN/IT UI strings now route through `Locale`, enabling full localization of the component library. (#275)
- **Command layer wired into the live editor** (`rich_text`): commands apply through `DocStore::apply`, giving the editor a programmatic, undoable command pipeline (#168/#177). (#277)
- **Diagnostics overlay on Unfold nodes**: compile-style diagnostics surface directly on canvas nodes (#129). (#280)
- **Unfold opaque node**: first-class source-preserving fallback renders constructs the widget set does not model yet, so no graph information is lost (D5). (#282)
- **Type annotation chips**: types display inline on Unfold nodes for at-a-glance signature info (#140). (#285)
- **Destructuring block**: complex match patterns render as destructuring blocks on the canvas (#137, D12). (#286)
- **Routed-edges canvas bridge** (showcase): the graph-layout page now demonstrates interactive routed edges between canvases. (#288)

### Fixed
- **December bug-hunt wave**: 50+ file sweep fixing component behavior, chart rendering and SCSS token issues found across the crate during the 2026-12 audit. (#80)
- **Bug-hunt review follow-up**: stepper, hotkey, `compute_min_max` and icon-pack fixes from the first wave's review. (#82)
- **98-issue audit close-out**: styles, accessibility, API coherence and showcase fixes completed in one pass; fonts are now self-hosted so no external font requests leak user data. (#96)
- **Hardened `js_string` + focus restore** (a11y): new hardened `crate::a11y::js_string` helper fixes JS interpolation in `use_focus_restore`, closing an injection vector via ids (#113). (#117)
- **Escape eval-interpolated ids** (a11y): all ids interpolated into `document::eval` now go through `js_string` (#113). (#123)
- **Rich-text consolidated fixes**: WYSIWYG bug fixes and editor overhaul, Fase 0 covering issues #106, #93 and #147–#157. (#172)
- **Panic guards across numeric components**: NaN, min>max and slice-out-of-bounds inputs no longer panic in VirtualList, ProgressBar, Slider, AspectRatio, DataTable and DatePicker. (#242)
- **Showcase sidebar cleanup**: removed duplicate collapse chevron; the header hamburger is now the single control. (#243)
- **Escape listener keys in hooks** (a11y): idle.rs and scroll.rs listener keys escaped via `js_string`. (#244)
- **Dropzone correctness**: single delivery channel, no fabricated file metadata, and drag-state flicker guards. (#245)
- **Semantically correct showcase icons**: 10 demo pages now use icons that match their meaning (1 high, 9 medium severity). (#246)
- **Legible cable labels**: contrast fixed, overlaps eliminated, graceful degradation on narrow viewports (`shadow-canvas`). (#248)
- **Marquee selection listener hygiene**: pointer listeners registry-tracked; `enabled=false` now fully detaches them. (#249)
- **SCSS audit cleanup**: invalid color values, undefined duration tokens, duplicate z-index entries, timeline line, switch md thumb, dead keyframes and missing font weights all fixed. (#250)
- **Medium bug bundle**: dropdown focusout race, affix listener leak, carousel index snapshot, number_input clamp and spoiler overflow (issue #90). (#251)
- **Command palette correctness**: filter now resolves at keypress time so Enter always runs the highlighted action. (#252)
- **Mixed bugfixes**: DataTable pagination, PinInput space handling, NumberInput double `on_change`, and Form `is_dirty` tracking. (#253)
- **Unified font-size token fallbacks** (`shadow-canvas`): stale dual-fallback values dropped for consistent typography (#233). (#254)
- **Icon dispatch overhaul**: Phosphor routing, prop propagation, full 98-kind dispatch tables and unified `*Icon` components in `shadow-icons` (#105). (#255)
- **DateRangePicker dismissal**: Escape key, outside click and clear button now all dismiss the popup. (#256)
- **TextInput clear button** fires `on_change` so controlled inputs stay in sync (#158). (#260)
- **Connection artifacts eliminated**: no more visual glitches on connections when nodes are placed close together (`shadow-canvas`). (#261)
- **Stale signal snapshots**: `use_effect`/JS reactivity fixed across CommandPalette, Hooks, Affix and Dropdown. (#262)
- **Bounded untrusted HTML paste** (`rich_text`): pasted HTML size is capped before parsing, mitigating DoS via huge clips (Closes #176). (#263)
- **Overlay keyboard + ARIA pass 1**: Popover, ContextMenu, HoverCard, LoadingOverlay, Modal/Drawer, Menubar, NavLink and SidebarMenu gain proper keyboard interaction and ARIA semantics. (#267)
- **Showcase audit fixes**: radar keys, live affix configurator, page clamp, per-instance signals, theme scheme handling, icon count and calendar view corrected (issue #112). (#269)
- **Chart correctness**: scale, orientation and series rendering fixed across chart components (#104). (#270)
- **Accessibility residues pass**: indeterminate-state ARIA, Tree/List keyboard nav, Select ArrowUp handling, Rating half-star and Masonry lightbox fixes (#116). (#271)
- **RadioGroup keyboard navigation**: plain radios are now reachable and operable by keyboard. (#272)
- **API incoherence cluster resolved**: masonry responsiveness, duplicate APIs and misleading tests fixed (issue #94). (#274)
- **Theme engine + a11y hook fixes**: `use_theme` fallback, reactive ThemeProvider, focus restore, scroll lock and token protection all corrected. (#276)
- **Placeholder icons removed**: the '?' placeholder icons are gone from the showcase top navigation bar. (#278)
- **Overlay/structure keyboard + ARIA pass 2**: AlertDialog, ContextMenu, NavigationMenu, Masonry, Resizable and Tree gain proper keyboard interaction and ARIA semantics (#91). (#279)
- **`use_local_storage` no longer clobbers edits**: initial load race that overwrote user changes fixed (#162). (#281)
- **Dead public APIs & unguarded panics**: dead API surface removed and `use_context` panic paths guarded (#108). (#283)
- **ClearFormat strips headings**: heading block formatting H1–H6 is now stripped by ClearFormat (Closes #174). (#284)
- **CodeBlock tokenizer comments**: language-specific `#` comment rule fixes mis-highlighted comments in hash-comment languages (#161). (#287)
- **Dead/residue public API cleanup**: util seam, FormOptions, PinInputType, Masonry, Resizable, Timeline, OverflowSet and Chip residues resolved. (#290)
- **Reactivity of Stepper/Accordion/Breadcrumbs**: peek-based `use_effect` replaced with render-time guarded sync, fixing stale state transitions (#98). (#292)
- **Coherent icon feature gating**: component icon usages un-gated, chart_core build fixed and the icon module made public (#100). (#297)
- **Stale async task cancellation**: stale eval-recv tasks are cancelled on effect re-run, plus an intersection-observer rAF generation guard prevents out-of-order updates (#99). (#298)
- **Residual i18n strings routed through Locale**: remaining hardcoded EN/IT strings localized; NumberInput step/precision validated (closes #114). (#305)

### Performance
- **Modularized themes & compile times** (`theme`): theme presets split into modules, cutting incremental compile times for downstream consumers. (#77)
- **Shrunk WASM bundle**: reduced release WebAssembly output size for faster app loads. (#78)

### Dependencies
- **serde_json 1.0.157** [security]: security update pulled in via renovate. (#71)
- **serde 1.0.230**: dependency refresh. (#72)
- **tokio 1.54.2 → 1.55.1**: three sequential tokio updates keeping the async runtime current. (#73, #124, #178)
- **gloo-timers 0.3 compatibility** (`fix(deps)`): js-sys-compatible pin for exact-pin stacks, unblocking downstream projects such as the-mind (#168). (#218)
- **gloo-timers 0.4**: dependency update on top of the compat fix. (#264)
- **html5ever 0.40**: parser dependency updated for the rich-text pipeline. (#265)

### Testing
- **Real behavior assertions**: misleading placeholder tests replaced with assertions that observe actual component behavior. (#268)
- **Verification scripts repaired** (issue #110): CLI dispatch, ripgrep fallback, audit coverage and safe deploy paths fixed so the CI/audit tooling is trustworthy again. (#289)
- **Phosphor fallback regression guard**: tests pin alignment/coverage of Phosphor icon fallbacks against future renames (#235). (#296)

### Refactoring / Breaking-ish Notes
- **Workspace crate split** (Closes #81): foundation modules extracted into new workspace crates `shadow-a11y`, `shadow-tokens` and `shadow-hooks`; the `shadow-design` facade re-exports them unchanged, but consumers building against internal module paths should import from the new crates. This pre-release also unifies all sibling crates (`shadow-design`, `shadow-a11y`, `shadow-tokens`, `shadow-hooks`, `shadow-icons`, `shadow-editor`, plus `shadow-canvas` and `shadow-graph` via #312) under the single version **1.0.0-alpha.1** so workspace dependencies always resolve in lockstep, and publishes all eight of them to crates.io. (#309, #312)
- **`cargo fmt` cleanup on main** (issue #189): formatting-only commit to keep diffs clean for downstream cherry-picks. (#310)

---

## [Unreleased]

### Added
- **`Locale` (issue #92)**: new keys covering previously hardcoded UI strings — coachmark navigation (`step_of` template with `format_step_of()`, `back`, `next`, `previous`, `finish`), `menu`, carousel accessibility labels (`carousel_label`, `previous_slide`, `next_slide`, `go_to_slide` template with `format_go_to_slide()`), calendar `month_names` (12) and `weekday_short` (7, Monday-first), `download`, `share`, `drop_files_title`, `accepted_formats`, `back_to_top`, avatar `presence_*`, chat `delivery_*`, `toggle_suggestions`, transfer-list move buttons, `collapse_path`, and `notifications`. Populated in both `Locale::english()` and `Locale::italian()`.
- **Tests (`issue92_tests.rs`)**: regression guard asserting the new locale keys are populated and that component sources contain no re-introduced hardcoded UI literals.
- **`Locale` (issue #114)**: new keys covering the residual hardcoded strings from the audit remainder — chart tooltip labels (`chart_percentage`, `chart_point` template with `format_chart_point()`, `chart_z_weight`, `chart_cell` template with `format_chart_cell()`, `chart_value`), textarea counter (`char_count` template with `format_char_count()`), and slider accessibility labels (`slider`, `minimum`, `maximum`, `slider_min_label`/`slider_max_label` templates with `format_slider_bound()`). Populated in both `Locale::english()` and `Locale::italian()`.
- **`NumberInput` (issue #114)**: new public validators `sanitize_precision()` / `sanitize_step()` plus a finiteness guard inside `format_and_clamp_number()`; extreme or invalid `step`/`precision` props can no longer commit NaN.
- **Tests (`issue114_tests.rs`)**: regression guard asserting the new locale keys are populated, their templates behave, alert severity prefixes resolve from the active Locale, and component sources contain no re-introduced hardcoded literals.
- **`TextInput` / `Textarea` (`input`, `textarea`)**: added `on_change: Option<EventHandler<String>>` on `TextInput`, fired on every keystroke with the current value (matching the `Select`/`Checkbox` `on_change` idiom; `Textarea` already had it). Added `description: Option<String>` as the canonical helper-text prop on `TextInput`, `Textarea`, and `AutoResizeTextarea`.
- **Showcase**: `TextInput`/`Textarea` pages now use `description` and document the new `on_change` prop.

### Added
- **Theme (`DynamicTheme`)**: opt-in strict `--sd-*` namespace enforcement for `set_token` / `remove_token` via `DynamicTheme::strict()`, `set_strict_namespace` / `is_strict_namespace`, or `DynamicThemeBuilder::strict_namespace` (off by default, so existing callers are unaffected) (#103).

### Changed
- **Theme (`DynamicTheme`)**: `set_color_scheme` no longer overwrites tokens explicitly set by the caller — `DynamicTheme` now tracks a `customized` set and preserves those entries across scheme switches; `customized_tokens()` exposes the set (#103).
- **Theme (`DynamicTheme`)**: stricter emit-time validation in `to_inline_css_variables` / `to_css_variables`: values containing `url(...)`, `var(...)`, or CSS comments are now rejected on top of the existing `is_valid_token_value` checks (#103).
- **ThemeProvider**: the `theme` prop is now reactive — changing it after mount pushes the new value into the context `Signal<ThemeState>`, so `data-theme`, `data-sd-color-scheme` and the inline CSS variables follow, while imperative mutations through the context signal are preserved while the prop stays unchanged (#103).
- **`use_theme()`**: without a `ThemeProvider` in scope it now falls back to a component-local signal instead of panicking (#103).
- **`TextInput` / `Textarea` / `AutoResizeTextarea`**: `help_text` is now a legacy alias for `description` (ignored when `description` is set). Cross-component unification of `help_text` → `description` for `Radio`, `RadioCard`, and `NumberInput` is a pending follow-up.
- **i18n (issue #92)**: hardcoded EN/IT UI strings now route through `use_locale()`/`LocaleProvider` across `coachmark`, `dropdown`, `carousel` (aria-labels included), `date_picker` (month names, weekday headers, Previous/Next aria-labels — English defaults reproduce the previous visible strings), `document_card`, `attachment_card`, `select`, `transfer_list`, `breadcrumbs`, `chat`, `avatar`, `dropzone`, `affix`, and `notification`.
- **Notifications (issue #92)**: `NotificationHandle::info()/success()/warning()/danger()` no longer inject duplicate English titles; the toast category label is resolved from the active `Locale` and the container landmark aria-label falls back to `Locale::notifications`.
- **i18n (issue #114)**: residual hardcoded strings now route through `use_locale()`: `Alert` severity prefix (new `AlertVariant::localized_prefix()`; the old English defaults are reproduced exactly by the English preset), chart tooltips (`PieChart` percentage row, `ScatterChart` point title and Z/weight row, `Heatmap` cell title and value row), `Textarea` character counter (unbounded form only), and `Slider`/`RangeSlider` aria-labels. Note: with the default English locale the pie tooltip row now reads "Percentage" instead of the previously hardcoded Italian "Percentuale"; the Italian preset restores it.

### Fixed
- **`NumberInput` (issue #114)**: `step` and `precision` props are validated at the top of the component — non-finite or negative steps fall back to the precision-derived default `10^-precision` (`step == 0.0` stays a valid no-op), and precision is clamped to 100 decimals; `format_and_clamp_number()` additionally guards against non-finite rounding results so extreme inputs can no longer commit NaN.
- **a11y (`use_focus_restore`)**: focus is restored only on the open → closed transition; mounting with the overlay closed no longer consumes the snapshot or steals focus, and the closing render can no longer clobber the remembered opener (#103).
- **a11y (scroll lock)**: the body scroll-lock counter is now owned by Rust (a process-global atomic) instead of a JS `body.dataset` counter, so unlocks triggered by `use_drop` can never desync from the DOM state and over-release clamps at zero (#103).

### Changed (Breaking)
- **Badge (`badge`)**: Renamed prop `label: String` → `content: String` (RS-25 API convention: content props use `content`). No deprecated alias; update usages to `content`.
- **Tooltip (`tooltip`)**: `content` is now an optional `Option<String>` plain-text fallback for the bubble. `children` remains the trigger element (not bubble content); the bubble renders only non-empty `content`. Previously `content: String` was required.
- **Chat / Avatar (issue #92)**: `DeliveryStatus::label()` and `PresenceStatus::label()` now take `&Locale` and return `String` (they previously returned hardcoded Italian `&'static str`).
- **`NotificationVariant` (issue #92)**: `prefix()` replaced by `localized_title(&Locale)`.
- **`Dropzone` (issue #92)**: `title` prop is now `Option<String>`; when omitted it falls back to the localized `Locale::drop_files_title` instead of a hardcoded English default.

### Fixed
- **`shadow-icons` dispatch (issue #105)**: `IconPack::Phosphor` is routed to the Phosphor pack translator again (it was merged into the `Shadows` arm, so the translator had no call-site); external-pack elements now always receive `size`/`width`/`height`/`color`/`label` (and the spinner animation) via a shared wrapper instead of being dropped; the `dioxus-icon-component` pack falls back to the built-in Phosphor shape mapping when no translator is registered, and `set_translator` now overwrites instead of silently discarding a second registration; the `icons` and `dioxus-icons` lookup tables cover all 98 `IconKind`s with exhaustive matches (previously 44/98 with a silent fallback); the 98 `*Icon` components delegate to `get_icon` instead of rendering an identical HelpCircle placeholder when the pack is `Shadows` or disabled.

### Fixed
- **NavigationMenu (`navigation_menu`)**: link items with `href: Some(..)` now render as real `<a href>` anchors that navigate natively (the menu closes on activation); previously every item rendered as a `<button>` and the `href` was dead data. `on_select` is only invoked for items without `href` (documented on the prop).
- **Coachmark / TeachingBubble (`coachmark`)**: the previously dead `position` prop now emits a placement modifier class (`CoachmarkPosition::class_name()`; `Bottom` default emits none, preserving prior markup) and `target_id` is exposed as a `data-target-id` attribute on the root for external anchoring. The component still does not perform automatic anchoring itself.
- **Dropzone (`dropzone`)**: `accept` and `max_size_bytes` are now validated in Rust for both delivery paths (JS bridge and form-data change). Non-conforming files are filtered out of `on_drop` and trigger the existing rejection visual state (`sd-dropzone--reject` + XCircle icon), auto-cleared after 2 s or on the next drag-over. Removed the fabricated fallback `FileMetadata` (hard-coded 512 KB size) emitted when the form data carried no files — only real File API entries are reported now.
- **CopyButton (`copy_button`)**: the copied confirmation feedback is shown only when the clipboard write actually succeeds. The injected script now reports success back via `dioxus.send`; previously clipboard rejections were swallowed and the false-positive "copied" state was always shown.
- **Context guards (`list`, `accordion`, `popover`, `context_menu`, `hover_card`)**: subcomponents no longer panic when rendered outside their parent (`ListItem`, `AccordionItem`/`AccordionControl`/`AccordionPanel`, `PopoverTrigger`/`PopoverDropdown`, `ContextMenuTrigger`/`ContextMenuContent`/`ContextMenu*`, `HoverCardTrigger`/`HoverCardDropdown`). They render in a degraded standalone state instead (e.g. `PopoverDropdown` outside a `Popover` renders nothing, as it is always closed). `use_context_menu()` now returns a detached handle backed by local state outside a `ContextMenu` subtree instead of panicking (its doc comment previously documented the panic).

---

## [0.7.0] — 2026-11-23

### Added
- **New Crate `shadow-icons` (`0.1.0`)**: Extracted all icon types, rendering primitives, and external icon-pack adapters into a standalone Dioxus library crate at `icons/`.
  - **Per-pack Cargo features**: `pack-dioxus-icons-phosphor` (default), `pack-icons`, `pack-dioxus-icons`, and `pack-dioxus-icon-component`.
  - **Global default pack & proxy API**: `set_default_icon_pack`, `default_icon_pack`, `get_icon`, `Icon`, `SvgIcon`, and `RenderSvgIcon` with automatic fallback to a 404 icon when a pack feature is disabled.
  - **98 Dead-Code-Eliminated Icon Components**: Added 98 standalone `<XxxIcon />` components (`ChevronRightIcon`, `CheckCircleIcon`, `SunIcon`, etc.) with `pack`, `size`, `width`, `height`, `filled`, `color`, `class`, and `label` props, allowing unused icons to be eliminated at link time.
- **Showcase**: Migrated all 98 sidebar entries to unique icons, switched showcase to `IconPack::Phosphor` via `shadow-icons`, and added installation & architecture docs on `/icons`.

### Changed (Breaking)
- Removed `shadow_design::icon` and its `prelude` re-export; `shadow-design` now depends on `shadow-icons` when the `icon` feature is enabled.

---

## [0.6.0] — 2026-11-20

### Added & Improved
- **RichTextEditor Overhaul (`rich_text`)**: Rebuilt with WYSIWYG, raw Markdown, and Split modes (`RichTextMode`), modular toolbar primitives (`RichTextToolbar`, `RichTextControlsGroup`, `RichTextControl`, `RichTextCommand`), active formatting detection, cursor-preserving Markdown edits, safe URL validation, and `Locale` integration.
- **Pure Black Void & Self-Contained `--sd-*` Tokens**: Standardized `#000000` pure-black void (`--sd-surface-void`) with self-contained `--sd-*` CSS custom properties (`crate/scss/_tokens.scss`, `Theme::to_css_variables()`), 6 presets (`shadow`, `obsidian`, `crimson`, `cyan`, `emerald`, `cartoon`), semantic `z('<layer>')` Z-index layers, and elimination of hardcoded violet/dark leaks across component SCSS.
- **Ergonomic Optional Props & `use_controllable_signal`**: Stateful components (`RichTextEditor`, `SegmentedControl`, `TextInput`, `Switch`, `Modal`, `Select`, etc.) accept optional `Signal<T>` props and default blocks via `use_controllable_signal` for zero-boilerplate prototyping.
- **69 Native SVG Icons (`icon`)**: Expanded `IconKind` to 69 geometric 1.5px-stroke icons, adding rich-text formatting and UI glyphs (`Bold`, `Italic`, `Underline`, `Strikethrough`, `Highlighter`, `Heading1`–`Heading3`, `List`, `ListOrdered`, `Quote`, `Table`, `Link`, `Image`, `RemoveFormatting`).
- **Expanded `Locale` & English Showcase**: Centralized English default UI strings in `Locale` (`Locale::english()`), reorganized the showcase into **9 balanced English categories**, and translated all workspace documentation and showcase copy to English.
- **Nushell Automation (`scripts/AI/`)**: Added reusable Nushell (`0.99.0`) audit, SCSS token migration, class-verification, documentation/i18n parity, and workspace verification scripts (`1-lib.nu` .. `7-fix-scss-tokens.nu`).

---

## [0.5.0] — 2026-10-24

Major architectural release bringing Shadow Design to an enterprise standard for Dioxus 0.7, introducing **8 complete Epics** with over 35 new components: responsive layout primitives, advanced floating overlays, tactile micro-interactions, a reactive hooks and form validation engine, complex tooling extensions, a native SVG data-visualization suite, rich content, and collaborative navigation.

### New Features & UI Components

#### Layout Primitives & Containers (Epic #9)
- **Grid & SimpleGrid (`grid`)**: Responsive 12-column grid with mobile/desktop breakpoints, tokenized gaps, and `GridCol` subcomponent, plus `SimpleGrid` for equal-width auto-adaptive columns.
- **Group (`group`)**: Horizontal Flexbox primitive with configurable wrapping, alignment, justification, and `grow` expansion.
- **Stack (`stack`)**: Vertical Flexbox primitive with tokenized spacing and semantic alignment.
- **AspectRatio (`aspect_ratio`)**: Aspect-ratio container preventing Cumulative Layout Shift (CLS) with standard presets (16:9, 4:3, 1:1, 21:9, 9:16).
- **Center (`center`)**: Utility container for bidirectional centering in block or inline modes.

#### Floating Overlays & Context Menus (Epic #7)
- **Popover (`popover`)**: Trigger-anchored floating panel with 12 geometric alignments, integrated arrow, outside-click dismissal, and Escape support (`Popover`, `PopoverTrigger`, `PopoverDropdown`).
- **HoverCard (`hover_card`)**: Rich hover preview card with configurable open/close delays and pointer-over persistence.
- **ContextMenu (`context_menu`)**: Pointer-anchored right-click menu with keyboard shortcuts and checkbox/radio items.
- **AlertDialog & ConfirmDialog (`alert_dialog`)**: Blocking confirmation dialogs with backdrop and focus handling for destructive or critical actions.
- **Coachmark & TeachingBubble (`coachmark`)**: Element-anchored step-by-step onboarding guides with progress indicators and interactive navigation.
- **SpeedDial & FAB (`speed_dial`)**: Floating Action Button with 4-direction radial/linear expansion for secondary quick actions.
- **Affix & BackToTop (`affix`)**: Viewport-pinned overlay containers with scroll-threshold activation and smooth `BackToTop` trigger.

#### Tactile Micro-Interactions (Epic #13)
- **Burger (`burger`)**: Animated three-line icon transitioning smoothly to Close/X for mobile menus.
- **CloseButton (`close_button`)**: Accessible close button primitive with color variants and tactile feedback.
- **CopyButton (`copy_button`)**: Quick clipboard copy button with timed visual confirmation state.
- **Indicator (`indicator`)**: 9-quadrant notification overlay badge with processing glow pulse and compact dot mode.
- **Highlight (`highlight`)**: Reactive search-query text highlighter with theme-aware styling.
- **LoadingOverlay (`loading_overlay`)**: Async loading veil with spinner and blurred backdrop.
- **Fieldset (`fieldset`)**: Semantic form grouping container with coordinated borders and customizable legend.
- **MarqueeSelection (`marquee_selection`)**: Elastic cursor-drag selection rectangle with pointer capture and collision detection.
- **Keytip (`keytip`)**: Floating keyboard shortcut hint badges for keyboard-driven navigation.

#### Reactive Utilities & Form Engine (Epic #14)
- **Form & UseForm (`form`)**: Reactive form validation engine with composable validators (`Required`, `Email`, `MinLength`, `MaxLength`, `Pattern`, `Custom`), field state tracking, and error management.
- **Reactive Hooks (`hooks`)**:
  - `use_clipboard`: Asynchronous clipboard integration with timed auto-reset.
  - `use_debounced_signal`: High-frequency input debouncing.
  - `use_hotkey`: Global or scoped keyboard shortcut listener with modifier keys.
  - `use_idle`: Configurable user inactivity detection.
  - `use_intersection_observer`: Viewport visibility and lazy-loading observer.
  - `use_local_storage`: Reactive browser `localStorage` persistence.
  - `use_media_query`: Dynamic CSS media-query listener.
  - `use_window_scroll`: Reactive window scroll coordinates and programmatic scroll control.
  - `use_click_outside`: Outside-click boundary detection.

#### Complex Extensions & Tooling (Epic #8)
- **CommandPalette (`command_palette`)**: Global `Ctrl+K` command overlay with fuzzy search, grouped actions, icons, and keyboard navigation.
- **DatePicker & CalendarView (`date_picker`)**: Full calendar with month/year navigation, leap-year support, range selection, and localization.
- **Dropzone (`dropzone`)**: Drag-and-drop file upload zone with previews, MIME-type validation, and loading indicator.
- **Resizable (`resizable`)**: Horizontal and vertical split-pane resizer with pointer-drag engine and flexible proportions.
- **Carousel (`carousel`)**: Animated media/content slide carousel with navigation controls and dot indicators.
- **VirtualList (`virtual_list`)**: High-performance viewport-windowed list virtualization for large datasets.
- **CodeHighlight (`code_highlight`)**: Source code viewer with multi-language syntax tokenizer and line numbering.

#### Native SVG Charts Suite (Epic #10)
- **Chart Primitives (`chart`)**: `ChartContainer`, dynamic hit-tested `ChartTooltip`, `ChartLegend`, and responsive `ChartGrid`.
- **AreaChart & LineChart**: Linear and spline curves with neon gradient fills and multi-series support.
- **BarChart**: Vertical and horizontal bar charts with grouped or stacked series.
- **PieChart & DonutChart**: Pie and donut charts using native SVG trigonometric arc calculations.
- **RadarChart**: Multi-dimensional radar charts for benchmarking and skill matrices.
- **ScatterChart & BubbleChart**: Cartesian scatter plots with dynamic bubble radius scaling.
- **Sparkline**: Compact inline charts for metric dashboards and telemetry cards.
- **GaugeChart & RadialBar**: Speedometer gauges and radial progress arcs for percentages and thresholds.
- **Heatmap & CalendarHeatmap**: Matrix heatmaps and annual GitHub-style activity grids.

#### Rich Content & Media (Epic #11)
- **RichTextEditor (`rich_text`)**: WYSIWYG rich text editor with bidirectional Markdown/HTML conversion, contextual toolbar, and formatting shortcuts.
- **DocumentCard (`document_card`)**: Interactive document/attachment card with previews, format badges, and quick actions.
- **MasonryGrid (`masonry`)**: Dynamic multi-column masonry layout with integrated modal Lightbox for images.
- **MediaCard (`media_card`)**: Fixed aspect-ratio media card with text overlay and tactile hover lift.

#### Advanced Navigation & Collaborative Tooling (Epic #12)
- **NavigationMenu (`navigation_menu`)**: Enterprise horizontal navigation bar with multi-column mega-menus and preview cards.
- **OverflowSet & ResponsiveToolbar (`overflow_set`)**: Width-aware toolbar moving overflow actions automatically into a "More" dropdown.
- **TransferList (`transfer_list`)**: Dual-column list selector (Source/Target) with search and bulk transfer actions.
- **Facepile (`facepile`)**: Overlapping avatar cluster with status indicators and `+N` overflow counter.
- **ActivityFeed (`activity_feed`)**: Rich collaborative timeline for events, audit logs, comments, and inline replies.

### SCSS Design System & Polish
- Completed SCSS integration with dedicated BEM partials for every component in `crate/scss/components/`.
- Global selector refactoring and standardized Z-index layering in `_zindex.scss`.
- Added new native SVG icons to `IconKind` (`Plus`, `Search`, `Calendar`, `Upload`, etc.).
- Centralized reactive `VERSION` constant via `env!("CARGO_PKG_VERSION")`.

### Fixes & Optimizations
- **Resizable**: Fixed Dioxus hook-slot corruption panic by removing nested `use_unique_id` calls inside `use_signal`.
- **CommandPalette**: Enabled global keyboard navigation via native `window` event listeners.
- **Hooks**: Eliminated infinite re-render loops by mounting DOM listeners once with `use_hook` and browser timers.
- **Static Audit & WAI-ARIA**: Aligned ARIA attributes (`role`, `aria-expanded`, `aria-selected`, `aria-invalid`) across form controls and overlays.

---

## [0.4.0] — 2026-10-20

Major release adding **20 new modular UI components and features** for Dioxus 0.7, including an advanced form suite, continuous inputs, data display, a 5-zone master layout, rich navigation, and a reorganized showcase.

### New Features & UI Components
- **AppShell (`app_shell`)**: 5-zone responsive master layout (`Header`, `Navbar`, `Aside`, `Main`, `Footer`) with collapse support, strict z-index layering, and perimeter specular highlight.
- **ColorPicker & ColorInput (`color_picker`)**: 2D saturation/lightness gradient picker, Hue/Alpha sliders, 3/6/8-digit Hex parser/formatter, RGB controls, and preset swatch palettes.
- **PinInput & OTP (`pin_input`)**: Sequential input boxes for PIN, OTP, and 2FA codes with auto-advance, masking, backspace handling, and numeric/alphanumeric filters.
- **NumberInput (`number_input`)**: Numeric input with tactile up/down steppers, decimal precision, configurable step, and `min`/`max` clamping.
- **Radio & RadioGroup (`radio`)**: Exclusive selection with horizontal/vertical orientation, reactive context `disabled` propagation, color variants, and `RadioCard`.
- **Slider & RangeSlider (`slider`)**: Continuous slider and dual-thumb range slider with step marks, snap-to-step, and hover/drag floating tooltips.
- **Rating (`rating`)**: Star/icon rating with half-step fractional values, hover preview, click selection, and read-only mode.
- **Chip & ChipGroup (`chip`)**: Interactive filter/tag pills supporting single and `multiple` selection modes.
- **Accordion & Collapsible (`accordion`)**: WAI-ARIA expandable panels with single or multiple expansion and shared context reactivity.
- **Spoiler (`spoiler`)**: Progressively disclosed container with bottom fade overlay and toggle button.
- **Table & DataTable (`table`)**: Semantic data tables with custom headers, row hover, native pagination, and client-side column sorting (`ascending`/`descending`).
- **Timeline (`timeline`)**: Vertical event timeline with semantic bullets and solid/dashed connector lines.
- **List & ListItem (`list`)**: Ordered, unordered, and icon-prefixed lists with configurable spacing.
- **ScrollArea (`scroll_area`)**: Bidirectional scroll container with auto-hide micro-scrollbars, gradient fade edges, and overscroll containment.
- **Breadcrumbs (`breadcrumbs`)**: Hierarchical breadcrumb navigation with configurable separators, automatic `max_items` ellipsis collapse, and list-style reset.
- **Pagination (`pagination`)**: Complete pagination bar with ellipsis jumps, navigation arrows, and active page state.
- **NavLink & SidebarMenu (`nav_link`)**: Sidebar navigation items with active neon indicator, trailing actions, badges, and collapsible nested submenus.
- **BottomNavigation (`bottom_navigation`)**: Mobile bottom bar with safe-area padding, micro-glow, and centered active pill.
- **Stepper (`stepper`)**: Horizontal and vertical multi-step wizard indicators with `StepperCompleted` state.
- **Menubar & CommandBar (`menubar`)**: Desktop-style horizontal menu bar with anchored dropdowns, keyboard shortcuts, and separators.

### Showcase Reorganization & Search Palette
- **Full Alignment (47 Components)**: 1:1 synchronization across router, sidebar (`SidebarView`), and `Ctrl+K` `SearchPalette`.
- **7 Semantic Categories**: General, Layout & Structure, Navigation, Inputs & Forms, Data & Feedback, Overlays & Modals, Chat & P2P Mesh.

### Fixes & Architectural Refinements
- **Breadcrumbs**: Fixed ellipsis bounds calculation and enforced horizontal flex layout.
- **Pagination**: Fixed native horizontal alignment of page and jump buttons.
- **ScrollArea**: Added `overscroll-behavior` containment, higher scrollbar thumb contrast, and scroll reset on demo switch.
- **Radio & Accordion**: Fixed reactive `disabled` and expansion propagation via context signals.
- **Slider**: Refactored to reuse the native `Tooltip` component internally.
- **Crate Packaging**: Included `build.rs` in the published package for reliable SCSS rebuild notifications (`cargo:rerun-if-changed=scss`).

---

## [0.3.0] — 2026-10-14

Major release introducing 11 new UI components and modular features, a complete selection suite (`select`), auto-sizing multiline `textarea`, an inline collapsible showcase sidebar, button glow color harmonization, and accessibility/typography refinements.

### New Features & UI Components
- **Advanced Selection Suite (`select`)**: `Select`, `MultiSelect` with removable tags, `Combobox` with live search/filtering, and `SelectItem` builder helpers (`.with_description()`, `.with_group()`, `.disabled()`).
- **Multiline Textarea (`textarea`)**: Auto-sizing `Textarea` / `AutoResizeTextarea` with character counter and validation states.
- **Avatar (`avatar`)**: 5 sizes (`Xs`–`Xl`), circular/rounded shapes, presence indicator, and initials fallback.
- **Chat & MessageBubble (`chat`)**: Asymmetric `Incoming`/`Outgoing` message bubbles with security badges, timestamps, and `DeliveryStatus`.
- **Progress Bars (`progress`)**: Determinate and indeterminate linear progress bars with themed glow and color variants.
- **AttachmentCard (`attachment_card`)**: File/transfer cards with progress bar, file-type icons, and quick action buttons.
- **ContactCard (`contact_card`)**: Node and profile cards with integrated avatar, status, and quick actions.
- **SegmentedControl (`segmented_control`)**: Tactile segmented selector with `full_width`, icons, and responsive layout.
- **Divider (`divider`)**: Horizontal and vertical separators with optional centered labels.
- **TreeView (`tree`)**: Collapsible hierarchical tree view with contextual icons and selection handling.
- **Skeleton (`skeleton`)**: Shimmer loading placeholders for text, avatars, and cards.
- **Accessibility & Keyboard Navigation**: W3C APG roving tabindex and arrow-key navigation for `tabs`, plus global `Ctrl+K` Search Palette.

### SCSS Design System & Showcase
- **Collapsible Inline Sidebar**: Replaced overlay drawer with a native inline left sidebar collapsing smoothly from 256px to a 64px icon rail.
- **Button Glow Harmonization**: Button `--glow` shadows match the semantic variant (`Danger`, `Success`, active preset `Primary`, and neutral secondary variants).
- **Showcase Feature Badges**: Dynamic display of the 29 modular Cargo feature flags on the home page.

### Fixes & Optimizations
- **MessageBubble Layout**: Confined card styling strictly to the bubble element rather than the full-width flex wrapper.
- **Button Loading States**: Removed the hardcoded `"Loading..."` label in favor of the centered animated SVG spinner.
- **Checkbox Native Visibility**: Hidden the native browser checkbox with `.sd-visually-hidden`.
- **Vertical Divider**: Eliminated duplicate vertical lines between container and line element.
- **SegmentedControl Clipping**: Fixed label/icon overflow inside `full_width` cards.
- **AttachmentCard Spacing**: Added top padding above the progress bar when the description is omitted.
- **Showcase Animations**: Enabled `.sd-motion-demo` animations even when OS `prefers-reduced-motion` is set.

---

## [0.2.0] — 2026-10-11

Release introducing the 3-level cascading theme engine, `serde` support with `localStorage` persistence, the interactive **Theme Builder** studio, CSS Cascade Layers structural fixes, and strict Cargo feature isolation.

### New Features
- **Multi-Level Theme Engine (Levels 1 / 2 / 3)**:
  - Arbitrary accent colors via `PrimaryColor::Custom { name, hex, css_prefix }` with automatic CSS slug derivation.
  - `ElevationStyle` enum with 4 depth modes: `NeonGlow`, `HardBlock`, `SoftElevated`, `Flat`.
  - Level-2 `ComponentOverride` for per-component base class, variant, shadow, and modifier customization.
  - Fluent `ThemeBuilder` API and runtime CSS custom property injection via `Theme::to_css_variables()`.
- **Serde Serialization (`serde`)**: Added `#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]` to `Theme`, `PrimaryColor`, `RadiusScale`, `GlowMode`, `ElevationStyle`, and `ComponentOverride`.
- **Interactive Theme Builder Studio (`/theme-builder`)**: Live theme studio with 4 tabs (Palette & Surfaces, Shapes & Elevation, Level-2 Overrides, JSON Import/Export), 6 quick presets (including *Cartoon Pop*), `localStorage` persistence, and Rust `ThemeBuilder` code export.

### Fixes & Improvements
- **CSS Cascade Layers**: Formalized `@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme;` and wrapped `_reset.scss` in `@layer sd-reset` so reset rules never override `.sd-btn` padding or borders.
- **Button & Icon Spacing**: Calibrated horizontal padding across sizes (`Xs`–`Xl`) with `box-sizing: border-box` and flexbox `gap`.
- **Card Borders & Finishes**: Sharp 4-sided borders, combined top specular hairline with outer shadows, crisp 1px header/footer dividers, and calibrated `RadiusScale` values (`Sharp`: 2px, `Medium`: 8px, `Soft`: 14px).
- **Eliminated Dioxus Style Warnings**: Replaced reactive `document::Style` interpolation with async injection into `<style id="sd-dynamic-theme-vars">` via `document::eval`.
- **Cargo Feature Isolation**: Declared internal `icon` dependencies across components (`input`, `checkbox`, `modal`, `alert`, `notification`, `tabs`, `drawer`, `dropdown`) and verified isolated compilation per feature.

---

## [0.1.0] — 2026-10-09

**crates.io Release Date**: Friday, October 9, 2026, 18:05:00 CEST (16:05:00 UTC)  
**Release Commit**: [`dc9678f689f08ca63ebb0d27128681edb7c49869`](https://source.shadowfenix.net/development/shadow-design/commit/dc9678f689f08ca63ebb0d27128681edb7c49869)  
**Metadata Prep Commit**: [`4b5a2993945afccbc2ffcda36b2c332c204cf86e`](https://source.shadowfenix.net/development/shadow-design/commit/4b5a2993945afccbc2ffcda36b2c332c204cf86e)

Initial public release of **Shadow Design** (`shadow-design`) on [crates.io](https://crates.io/crates/shadow-design).

### New Features & UI Components (Dioxus 0.7)
- **`Button` (`button`)**: BEM variants (`Primary`, `Secondary`, `Outline`, `Ghost`, `Danger`, `Success`), 5 size scales (`Xs`–`Xl`), native SVG spinner, icon slots, and tactile press feedback.
- **`Card` (`card`)**: `Default`, `Elevated`, `Interactive`, and `Metric` variants, 5 shadow levels (`CardShadow`), micro-glow, header/subtitle, and footer slot.
- **`TextInput` (`input`)**: Reactive `Signal<String>` binding, clickable left/right icons, error state, and clear button.
- **`Checkbox` (`checkbox`)**: 3 sizes (`Sm`, `Md`, `Lg`) with `indeterminate` and error states.
- **`Badge` (`badge`)**: Contrast status labels, rectangular or `pill` shapes, and animated `dot` indicator.
- **`Modal` (`modal`)**: Overlay dialog with open scale animation, click-to-close backdrop, and `Signal<bool>` control.
- **`Navbar` (`navbar`)**: Responsive top bar with 1px top specular highlight, brand, and action slots.
- **`Alert` (`alert`)**: Semantic banners (`Info`, `Success`, `Warning`, `Danger`) with native SVG icons and manual dismiss.
- **`Notification` (`notification`)**: Global Dioxus Context toast system (`NotificationProvider`, `use_notification`) with timed and manual dismissal.
- **`Tabs` (`tabs`)**: Horizontal tab navigation (`TabList`, `Tab`, `TabPanel`).
- **`Switch` (`switch`)**: Tactile toggle switches with labels, descriptions, and smooth thumb animation.
- **`Tooltip` (`tooltip`)**: 4-directional hover tooltips (`Top`, `Bottom`, `Left`, `Right`).
- **`Drawer` (`drawer`)**: Left/right slide-over panels with darkened backdrop.
- **`Dropdown` (`dropdown`)**: Trigger-anchored context menus with high z-index stacking to prevent clipping.
- **`Icon` (`icon`)**: Zero-dependency native 1.5px-stroke SVG icons.
- **`Typography` (`typography`)**: Geist typography components (`Heading` H1–H6, `Text`, `Kbd`, `Code`).
- **`Animation` (`animation`)**: Optical CSS transitions and micro-animations (Fade, Slide, Scale, Pulse Glow).

### Native SCSS Design System & Asset Pipeline
- **Zero-Tooling Style Integration**: Pure SCSS in `crate/scss/` exposed via `pub const STYLES: Asset = asset!("/scss/main.scss");` with zero TailwindCSS or Node.js dependencies.
- **4-Level Dark Craft Depth**: Graduated surfaces from `surface_0` to `surface_3`.
- **Reactive Theme Engine (`theme`)**: 5 color presets (*Ultraviolet Shadow*, *Obsidian Titanium*, *Crimson Phoenix*, *Cyber Cyan*, *Emerald Matrix*), `RadiusScale`, `GlowMode`, and zero-overhead static fallback when `theme` is disabled.

### Crate Architecture & Metadata
- **Modular Cargo Feature Flags**: Independent per-component feature flags plus `features = ["all"]`.
- **Dual Open Source License**: `MIT OR Apache-2.0`.
- **Workspace Exclusion**: Configured Cargo workspace root and excluded `showcase/` from crates.io publishing (`publish = false`).
