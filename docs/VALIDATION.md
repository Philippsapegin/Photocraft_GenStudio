# Release validation

## GenGate 0.10.5 / PhotoCraft 0.25.0 - 2026-12-30

- Installed the official Windows portable build at `.runtime/release0105/official` and checked the CLI revision `ce1b4ec6683c161b9686fd20ccd735539a729eaa`. The archive SHA-256 was `02b8f66fe19fbb1f60e7d2754c1edd085d89cc8b0b275e1d56b384235621b9e5`. Verified the publisher of the MSI and both original executables. Before release review, Setup 0.10.4 exited with code 2 and `needsPhotoCraft / updateGenGate` for this host. The user's editor and profile remained untouched.
- Reviewed [the release notes](https://github.com/storytold/photocraft/releases/tag/v0.25.0) and changes since 0.24.6. Export metadata, RAW units, Sharpen and path point deletion do not use the GenGate integration. The changed Preferences sections, menus, selection task bar, tool resets, layer transfer, proofing data and window lifecycle affect the integration.
- Checked the stock Preferences window separately. Windows 10 at 96 DPI reported a rectangular window without a region and a client origin one physical pixel below its outer top. This remains an upstream issue. GenGate only changes the native frames of its three palettes.
- Host validation passed 12 checks in the initial batch and 82 in the follow-up run with the test helpers on the Python import path. The installation preflight accepted the existing interpreter without requesting a new Direct runtime.
- The first launch exposed an unhandled Studio command in the new typed menu dispatcher. After the fix, the optimized editor opened Studio from Filter → Plug-ins. The routing test covered Preferences Apply/Cancel, ComfyUI Python fill, Direct Remove and Studio on Direct, ComfyUI Python and Gate. The selection test covered text edits, switching to the stock bar and back, masked generation, Expand, Harmonize and undo. Further fixes were confined to the LoRA windows and Object Selection. Those two suites ran again against the final binary.
- Object Selection now accepts the AI option in its command schema and applies it through the UI control channel. Synthetic selection passed at 8, 16 and 32 bits, including rectangle gestures, selection modifiers, subject, sky, background, undo/redo, cancellation, failure preservation and a 24 MP document. No checkpoints or cloud requests were used.
- Checked 20 native window states at 96 DPI in two themes. Compared client origins, clipping regions, rendered frames and the corresponding areas on the Windows desktop. Studio's top pixel matched the header before and after focus moved back to the editor. The LoRA browser measured 178, 650, 142 and 178 px for folders containing 1, 36, 0 and 1 files. Collapse and reopen restored the previous width. The final row's settings button fit fully within the list. Moving windows between displays with different DPI settings remains a manual check.
- Both deltas reconstructed the tested executables byte for byte. The ZIP passed CRC, clean install, update, editor refresh, restore and reinstall in a Unicode path with JSON and TOML settings. Setup self-tests passed with an empty form and with the isolated installed profile. The package contains 3,112 manifest files and has SHA-256 `b115ce9eec11bc567e799504910c43f673d63e74a3f32f8b3c430a60789a31a8`.
- The local upgrade from 0.10.4 / 0.24.6 completed without installer warnings. The installed CLI reported 0.25.0, both executable hashes matched and the installed runtime reported 0.10.5. Comparing normalized GenGate settings showed only the expected change to `runtimeRoot`. ComfyUI Gate stayed in Active mode. The desktop and Start menu shortcuts both point to the GenGate launcher.

Local evidence is in `.runtime/release0105/`, including `baseline.log`, the two `verified-*` folders, `setup-restore.log`, `local-profile-before/` and `local-installed-verified.json`.

## GenGate 0.10.3 / PhotoCraft 0.24.4 - 2026-12-10

- Installed the official portable 0.24.4 build in isolation and checked its publisher and archive hash. The existing 0.10.2 setup refused that build before changing any files because its patch only supported 0.23.1. Reviewed the upstream notes after this deployment attempt.
- Changes to verify on 0.24.4 include native Object Selection, Remove Brush, focus and drag across floating windows, Preferences and the automation bridge. The integration keeps the legacy JSON profile migration and writes its own section when the editor already has a TOML profile.
- Python validation ran 296 cases with 13 tensor cases skipped in the lightweight host. The subsequent focused runs passed 62 installer, routing, profile and preparation cases and 21 overlay and recovery cases. Native core and paint passed 33 GenGate cases, including queued Remove, selection fill and cancellation.
- Native coverage passed 303 object-related cases, including Object Selection, and 32 Remove Brush cases. Another 23 focused GenGate cases covered selection and update handling.
- Fresh preparation from the pinned tag succeeded. Repeating preparation after the duplicate migration hook fix preserved the generated profile migration file byte for byte.
- After the Preferences and keyboard fixes, targeted tests passed for saving new model components, Apply and Cancel, and keeping a held Backspace in the prompt. The optimized editor and CLI passed the isolated MCP scenarios for engine routing, prompt and layer metadata, segmentation and palette geometry. Synthetic workers supplied the image and mask results.
- Both binary deltas reconstructed the tested executables byte for byte. The ZIP passed its CRC and installation checks, including additive TOML settings, refresh, original restore and reinstall in a Unicode path. The package contains 2,575 manifest files and its SHA-256 is `3435a1df4953745168e4d137049b8db1ab2aedd204c38ebd956d7f1b3efbc9d7`.
- The local editor was updated to PhotoCraft 0.24.4 and GenGate 0.10.3. Verified both installed executable hashes and preserved the selected ComfyUI Gate engine, model folder and existing Direct and ComfyUI interpreters.

Evidence in `.runtime/release0103/` includes `upstream.json`, `baseline-deployment.json`, `python-tests-final.log`, `focused-resumed.log`, `overlay-recheck.log`, `native-genstudio-corrected.log`, `fresh-prepare-idempotence.exit`, `native-targeted-prompt-key-fix.exit`, `routing-live/report.json`, `smoke-segmentation-live.log` and `smoke-palette-isolated.log`.

## Engine / Preferences rework (unreleased) - 2026-11-13

- Three engine routes retain legacy `comfy` preferences as ComfyUI Gate and add `comfyPython` for built-in presets. Independent tool overrides, Studio Active/File source, hidden Gate preset components and generated-layer engine/source restoration have regression coverage.
- Targeted Python coverage included 100 routing/lifecycle/transport/model-adapter/preparation cases and 28 installer cases. Changed subsets were rerun after follow-up fixes; the final routing subset has eight passing cases, including atomic rejection while a cancelled worker finishes. Installer coverage preserves the new engine, tool overrides and workflow source during updates.
- Native GenGate coverage passed 33 engine and 47 UI cases. The menu test's obsolete Preferences-derived expectation was replaced with a comparison against native `plugin.install` and passed its focused rerun. Gate component visibility and restoration of Direct, ComfyUI Python, Gate Active and Gate File passed. All-target Clippy with warnings denied, dependency layers, panel commands, WASM and adversarial command panic-hunt checks passed.
- The installed ComfyUI Python starts the new private worker for Qwen, FLUX and FIBO with the selected external library, a matching owner and an unloaded model. A separate CPU-only library/API check verified the three model-family interfaces without loading checkpoints or importing ComfyUI server/nodes. No GPU Python dependencies or ComfyUI files were changed.
- Official MCP with an isolated profile and synthetic pixels passed Ai Fill through ComfyUI Python, Remove Brush through Direct, and Studio through Direct, ComfyUI Python, Gate Active and Gate File. It checked native menu placement, result import, engine metadata and negative prompts. Gate-only, mixed-engine and ComfyUI-preset Preferences screenshots were inspected; workflow rows are bounded and aligned.
- A local review launcher uses a separate copy of the user's preferences and the development runtime. The installed editor/profile and published 0.10.2 assets remain unchanged. Real inference through the new ComfyUI Python route has not been run; earlier accepted inference remains in [model validation](MODEL_VALIDATION.md).

Evidence: `.runtime/engine-rework-python.log`, `engine-rework-installer.log`, `engine-rework-routing-final.log`, `engine-rework-native-final.log`, `engine-rework-menu-final.log`, `engine-rework-clippy-final.log`, `engine-rework-build-final.log`, `engine-rework-layers.log`, `engine-rework-panels.log`, `engine-rework-wasm.log`, `engine-rework-panic.log`, `comfy-python-readiness/` and `engine-rework-reviewed/report.json`.

## GenGate 0.10.2 / PhotoCraft 0.23.1 - 2026-11-12

- Python: **278 tests, 265 passed, 13 skipped**. The full native editor/CLI/engine/UI run passed **10,984 tests**, ignored **43**, and exposed six failures. The Preferences adapter and initial prompt-bar placement were corrected; all six cases then passed within **127 focused tests** (11 GenGate settings, 99 native Preferences, 12 native layer transfers and five prompt-bar tests). Unaffected native suites were retained instead of repeated. Optimized HEIF editor/CLI, all-target Clippy with warnings denied, dependency layers, panel-command dispatch and WASM checks passed.
- Verified the official portable archive, executable hashes, Authenticode publisher and MSI identity against PhotoCraft `45066c48292e92229ada3459a83453439514c83d`. Fresh binary deltas reconstruct the final editor and CLI exactly. MSI identity was inspected without installing the operating-system package.
- PhotoCraft now embeds external translations. Preparation uses its exact `craft-i18n` pin `e02939ef009218e81c44e8ec001fbb7603461de4`, keeps the upstream cache clean, and adds GenGate rows in a private overlay. Case variants and Serbian locale migration are covered. Direct Cargo checks and release builds embed the same catalogs; the Russian native Preferences capture was inspected. Original catalog licenses and revision metadata are bundled.
- Preferences retains PhotoCraft's live-value merge and routes Apply/OK through GenGate validation and engine configuration. The prompt bar supplies its compact initial size, avoiding egui's larger first-frame estimate over small selections, and hides during canvas drags. All 12 original upstream layer-transfer tests pass with the bar enabled; diagnostic fixture changes were removed.
- The final packaged external updater upgrades actual published GenGate 0.10.1 / PhotoCraft 0.22.0 binaries through the signature-verified official 0.23.1 archive. Preferences, Constant LoRA steps, workflows and model sentinels survive; removal restores the exact signed originals. Personal-copy and 100%/150% setup probes retain their passed results after byte-identity checks of the unchanged implementation, rather than repeating those probes.
- Final editor/CLI and bundled runtime pass synthetic active-graph changes, prompts, references, batch/dimensions, recipe save/reopen and engine-specific settings. The free palette passes custom dimensions, text input, collapse/expand, reference retention and geometry restoration across restart; the final Custom-size capture was inspected. The collapse probe waits for a settled frame after resizing. No new real-model inference, model downloads or GPU dependency changes were performed; accepted coverage remains in [model validation](MODEL_VALIDATION.md).
- Final ZIP: **234,486,830 bytes**, SHA-256 `8eb737a73dbbc6818bc507df2033c81dcd5caf1bbcb6d3847862eba0d34f32fa`. All **2,544 manifest hashes**, ZIP CRC, packaged runtime source, four README images and local anchors passed. Package: `dist/0.10.2-final/`. Historical release tags and shipped assets are retained.

Evidence: `.runtime/release0102/upstream.json`, `python-delivery.log`, `unit-tests.log`, `native-fix-checks.json`, `layer-probe.json`, `layer-compact.json`, `final-package-checks.json`, `editor-update-integration.json`, `setup-ui-bundle.json`, `workflow-mcp.json`, `palette-smoke.json` and `i18n-smoke.json`.

## GenGate 0.10.1 Beta II / PhotoCraft 0.22.0 - 2026-11-10

- Python: **272 tests, 259 passed, 13 skipped**. Native editor, CLI, engine and UI suites: **9,627 passed, 42 ignored**. Optimized HEIF editor/CLI, all-target release Clippy with warnings denied, dependency layers, panel-command dispatch and WASM checks passed.
- Verified the official portable archive, executable hashes, Authenticode publisher and MSI identity against the registered 0.22.0 base at `5000240c6e5dc30a024d20f97a620c78eca10d1e`. Fresh binary deltas reconstruct the final executables exactly. The native update-window adapter retains the shared result dialog while routing installation through the external GenGate helper.
- Packaged personal-copy coverage passed with non-ASCII paths, read-only shared-host EXEs, large roaming preferences and inaccessible old-account paths. It preserves the source host/profile/models, reuses Direct without download, recovers preferences after official replacement, restores exact originals and safely cleans recovery backups. The underlying real ACL and account-boundary evidence remains in the Windows repair section below; no different-account UAC session was introduced.
- The first packaged 0.10.0-to-0.10.1 update exposed package-relative imports in two standalone entry points. Absolute imports and regression tests now cover the same script-loading mode. Final bundled CLI checks return `ready` for the supported editor and `getPhotoCraft` for a missing editor. The final package differs from the inspected baseline in only these two Python files; unchanged setup geometry and personal-copy code retain their passed probes.
- The final external-update integration upgrades actual published GenGate 0.10.0 / PhotoCraft 0.21.0 binaries through the signature-verified official 0.22.0 archive. Preferences, Constant LoRA steps, workflow and model sentinels survive; removal restores the exact signed 0.22.0 originals. Official MCP passes active-graph changes, both prompts, dimensions/batch, recipe save/reopen and engine-specific settings. The free palette passes movement outside the main window, collapse/expand, custom dimensions and geometry restoration across editor restart; screenshots were inspected.
- Source and bundled setup probes passed Explorer open/cancel, checkbox/caption controls, updater resume and completion states at 100%/150%. All options fit the taller layout without a scroll area. README images and local anchors match the package. Prior accepted real-model coverage stays in [model validation](MODEL_VALIDATION.md); these release checks use synthetic backends and do not modify GPU dependencies or load weights.
- Final ZIP: **234,139,522 bytes**, SHA-256 `3e14314631bf25a3b1ab805a1e2beb0d81a8ecadb52bcf22b66713db7483c7e6`. All **2,542 manifest hashes**, ZIP CRC, source-file identity and four README images passed. Package: `dist/0.10.1-final/`. Historical published tags/assets are retained; review candidates remain separate.

Evidence: `.runtime/release0101/upstream.json`, `python-final.log`, `native-checks.json`, `package-checks.json`, `final-package-checks.json`, `personal-integration.json`, `editor-update-integration.json`, `setup-ui-bundle.json`, `workflow-mcp.json` and `palette-smoke.json`.

## Windows standard-user repair candidate - 2026-11-09

The field-report repair uses a personal installation without elevating setup.
The account/profile/update/uninstall policy and issue-by-issue changes are in
[Windows installation](WINDOWS_INSTALLATION.md).

- **267 Python tests: 254 passed, 13 skipped.** Native GenGate suites: **32 engine + 47 UI passed**. Optimized HEIF editor/CLI, all-target release Clippy with warnings denied, layering and WASM checks passed.
- Real Windows ACL fixtures denied EXE launch and directory creation, then restored the original ACLs. Process/session SID comparison passed on the current session; the different-account case uses a synthetic SID pair. A real credential-based User/Admin session switch was not performed. A real newly copied private Python launched successfully; the multi-GB GPU dependency installation was replaced by a fixture, without modifying the user's GPU Python or loading weights.
- The packaged personal-copy integration starts from verified official shared-host files with read-only EXEs and a large roaming profile containing stale Admin paths. It verifies the personal destination and profile, exact source-file preservation, removal of stale paths, compatible Direct reuse without download, official-editor refresh after loss of add-on preferences, exact original restore and optional recovery cleanup. Models and the original roaming profile remain unchanged.
- The ordinary packaged install/update/restore case passed. The initial concurrent autofill fixture exceeded its 180-second harness limit during runtime copying; its repeat with a 300-second harness limit passed discovery, preference priority, Direct reuse, official-refresh recovery and restore. No product timeout was changed. Native MCP exercised both missing-state and replacement-runtime preference repair; active-workflow bridge, prompts, dimensions, batch and recipe preservation passed with a synthetic backend.
- Source/bundled setup probes passed Explorer open/cancel, checkbox/caption controls, updater resume and completion states at 100%/150%. Final UI bits match the inspected/probed window. PowerShell parsing and the actual session-account helper passed. The running-editor probe uses Win32 `CreateFileW` because Python CRT `open()` drops the sharing-violation code; the packaged helper distinguishes that lock from an ACL denial on the running user editor.
- Review candidate: `dist/standard-user-20261109-r5/GenGate-0.10.0-windows-x64-addon.zip`, **226,647,348 bytes**, SHA-256 `032279db426b978eea9f69c29737e12a2f98ba12b9b1b54e32e35feaf52476cc`. It is an unpublished hotfix candidate using the current package version, not a replacement for the shipped 0.10.0 asset. Published tags/assets and the user's working installation are unchanged.

Evidence: `.runtime/standard-user-fix/python-delivery.log`, `native-checks.json`, `acl.json`, `private-python.json`, `native-stale.json`, `personal-integration.json`, `autofill-integration.json`, `workflow-delivery-final.log`, `setup-ui-bundle.json` and `delivery.json`.

## GenGate 0.10.0 Beta II / PhotoCraft 0.21.0 - 2026-11-09

- Python: **253 tests, 240 passed, 13 skipped** in the lightweight host environment. Built optimized editor/CLI binaries with HEIF and embedded GenGate version **0.10.0**, then generated fresh deltas against the verified official originals. Native update suites: **14 engine + 29 UI passed**. All-target Clippy with warnings denied, dependency layer checks and WASM passed (24 crates plus HEIF codecs).
- Initial publication CI exposed one test comparing the short Windows temporary path (`RUNNER~1`) with its canonical spelling (`runneradmin`). The recovered-model-folder assertion now compares resolved paths. All 253 tests then passed again with the temporary directory deliberately accessed through a junction; runtime files and the validated ZIP are unchanged.
- Source and packaged setup passed Explorer open/cancel from an MTA host, Direct checkbox mouse/keyboard input, caption controls, resume/recovery, child exit-code handling and ready/success/warning/failure states at 100%/150% scale. The packaged window captures were inspected.
- Isolated packaged installation passed clean install, repeat update, official-editor refresh/reapply, original restore and reinstall. Autofill recovered saved paths and the latest preferences, retained ComfyUI-only choices, reused a compatible Direct interpreter without download, and recovered settings after official editor replacement removed add-on preferences. Workflow settings, unrelated preferences and shared-model sentinels survived; restore matched the official originals exactly.
- Packaged external-update integration upgraded the actual unsigned GenGate 0.9.8 / PhotoCraft 0.20.2 binaries through the signature-verified official 0.21.0 archive to this package. Settings/models survived and removal restored exact signed official 0.21.0 originals. Official MCP exercised the final editor/CLI and bundled runtime with a synthetic backend: active-graph changes, both prompt texts, workflow batch/dimensions, selection references, generated-layer LoRA recipe, native save/reopen/restore, engine-specific controls and tool-workflow settings passed.
- Real generation coverage and user acceptance are recorded in [model validation](MODEL_VALIDATION.md). Release packaging adds no new checkpoint/CUDA inference, model downloads or changes to the user's editor/GPU Python. Raw generation images/projects/logs are retained locally and excluded from source and release assets. Operating-system MSI installation and interactive UAC are not exercised by these packaged checks.
- ZIP: **226,629,373 bytes**, SHA-256 `be76c6bf86cae81ee6c61f9d0b55936de4a91c1493192146080067db9939a7bd`. All **2,535 manifest hashes**, ZIP CRC, packaged source and reconstructed executable hashes passed verification; earlier 0.9.8/0.9.9 local archives are unchanged. Package: `dist/0.10.0/`. The archive contains the add-on runtime and binary deltas; full PhotoCraft executables and model weights are excluded.

Evidence: `.runtime/release010/python-tests.log`, `ci-paths.json`, `native-checks.json`, `package-checks.json`, `setup-ui-source.json`, `setup-ui-bundle.json`, `addon-install.json`, `autofill-integration.json`, `editor-update-integration.json`, `workflow-mcp.json` and `final.json`.

## Unreleased real model acceptance and Ai Fill fixes — 2026-11-08

Real checkpoint/CUDA generation has now been exercised and reviewed by the user:
Qwen Image 2.1 Turbo, FLUX3 Klein and FIBO 2 Edit Turbo through Direct and native
ComfyUI fill workflows; FLUX3 also through Studio's active user graph. Earlier
runs cover segmentation, native brush tools, ComfyUI Qwen GGUF/SDXL graphs, and
Anima + Explorer Stein LoRA. See the [exact coverage, evidence and remaining
limits](MODEL_VALIDATION.md), including the untested Constant LoRA path.

Source-preserving Ai Fill and inward mask feathering passed focused host and CPU
tensor tests, followed by three real matched-seed repeats. The final images keep
all pixels outside the native selection unchanged. The displaced first FIBO
graph is excluded from the recommended examples; the aligned graph is retained.
These are unreleased changes. Published tags and release assets are unchanged.

## Unreleased external PhotoCraft updater - 2026-11-08

- Confirmed the signature failure in PhotoCraft's pinned updater: GenGate's rebuilt EXE is unsigned, while the native updater requires a valid current signature matching the official payload publisher. Replaced the native update handoff with the same external helper used by Setup. It accepts only editor versions supported by the package, pins official download hashes, verifies Authenticode publishers and MSI identity, waits for the editor to close, and preserves existing engine/model/workflow settings. Unsupported newer targets require a GenGate update first.
- Portable official files and the GenGate overlay commit through one recoverable transaction, including legal notices. Failure, safe cancellation, interrupted recovery, a corrupt restore backup and a newer editor appearing during preparation are covered. MSI uses the official Windows Installer package with the existing installation folder and scope; per-user upgrades explicitly clear `ALLUSERS` to avoid registering a second product. Installer failure/reboot and both scopes use synthetic process fixtures. A completed MSI followed by a GenGate failure retains the official editor and prepared runtime for retry.
- Python: **247 tests, 235 passed, 12 skipped**. Native update suites: **14 engine + 29 UI passed**. Optimized editor/CLI, all-target HEIF Clippy with warnings denied, layer checks and WASM passed. Fresh/repeated preparation matches all **2492** source inputs after text line-ending normalization.
- Official 0.21.0 portable EXEs and MSI passed real Windows signature verification; MSI ProductName, ProductVersion and UpgradeCode were read and verified without installation. **No real operating-system MSI upgrade or interactive UAC approval was performed.** Source and bundled form probes cover resumed settings, compact update mode and recovery to editable fields, Explorer open/cancel, caption controls and terminal statuses. Screenshots were inspected.
- Complete packaged integration updates the actual unsigned GenGate 0.9.8 / PhotoCraft 0.20.2 binaries using the verified official 0.21.0 archive and the new editor/CLI deltas. Workflows, Constant LoRA steps, unrelated preferences and shared-model sentinel survive. Installed bundles remain complete for later updates; removal restores the exact signed official 0.21.0 originals. No inference, model downloads or changes to the user's editor/GPU Python occurred.
- Local review package: `dist/editor-update-20261108-review/`; ZIP **226,612,658 bytes**, SHA-256 `a1f512c937b52ea2793003d0f72b36fda12aabf124a5d82b066297e56c3aaaca`. Evidence: `.runtime/editor-update-host-checks.json`, `editor-update-native-checks.json`, `editor-update-official-verification.json`, `editor-update-fresh.json` and `editor-update-packaged-integration.json`. Published 0.9.9 assets remain unchanged; no new release has been published.

## Unreleased PhotoCraft prerequisites - 2026-11-08

This earlier native-updater prototype is superseded by the external updater above; opening the native dialog did not validate its signature-dependent install step.

- Added setup preflight before dependency installation. Exact supported editor/CLI hashes allow installation; an older PhotoCraft offers its native updater, a newer editor directs to a GenGate update, and an unrecognized same-version build directs to the official supported release. Version labels never bypass binary compatibility checks.
- The updater action launches only a closed editor, authenticates its official loopback control channel and invokes `help.checkForUpdates`. Native PhotoCraft owns update confirmation, unsaved-document protection, download and restart. Existing editor instances are never duplicated or terminated; closing setup during handoff waits for the helper without killing PhotoCraft. Setup retains its fields and rechecks changed editor files before allowing installation. A compatibility change during backend validation returns a prerequisite result instead of a failed-install result.
- Python: **231 tests, 219 passed, 12 skipped**. UI probes cover old/newer/unknown/compatible editors, update/download actions, retained paths, no installer start on mismatch and deferred close during updater handoff. Source and packaged forms passed; screenshots were inspected.
- Official unmodified PhotoCraft **0.20.2** opened its actual native update window through the new handoff on an isolated profile. The update/install action itself was not submitted. A separate packaged integration rejected old binaries before any host/destination changes, accepted verified 0.21.0 files placed to simulate update completion, continued with the same setup request and preserved settings/models, then restored exact official binaries. No model inference or user-editor changes occurred.
- Local candidate: `dist/setup-compatibility-20261108/`; ZIP **226,697,765 bytes**, SHA-256 `1841c714336bc417b139e467457b9642b3a21eb59386692b47913c3e86f48cd1`. Evidence: `.runtime/setup-compat-checks.json`, `setup-compat-native.json`, `setup-compat-integration.json`. Published 0.9.9 assets remain unchanged.

## Unreleased setup autofill - 2026-11-07

- Setup discovers the last completed installation, native profile, known installation folders or a manually selected PhotoCraft/GenGate folder. Latest native preferences take priority over cached settings. Model/ComfyUI paths and Direct installation choice populate the form automatically; successful interactive setup remembers its location for future updates. Reading settings starts no engine and imports no GPU libraries.
- Missing native state/preferences can recover the Direct interpreter and folders from the selected installation's runtime metadata. Update transaction tests prohibit another Direct download and verify unchanged workflow, model paths and unrelated preferences.
- Python: **222 tests, 210 passed, 12 skipped**. Added eight discovery/remember tests and a runtime-recovery installation test. Native form validation exercises the actual debounced path-change callback, filled requests and Unicode paths, in both source and bundled setup. Inspected the final prefilled form.
- Complete packaged integration passed automatic location discovery, ComfyUI-only update, reuse of an existing Direct interpreter without download, recovery after official editor replacement and removal of its add-on preferences, and exact original-binary restore. User GPU Python and the running earlier setup were unchanged.
- New local candidate: `dist/setup-autofill-20261107/`; ZIP **226,689,521 bytes**, SHA-256 `c4ff0696ea48dc7885f83fa5ac0827123da7ec488eb0d9dd4eb87ea27b72a5c6`. Evidence: `.runtime/setup-autofill-checks.json`, `setup-autofill-integration.json`, `setup-autofill-final.json`. Published 0.9.9 remains unchanged.

## Unreleased setup rework - 2026-11-07

- Removed both custom dropdowns and their `ContextMenuStrip` lifecycle. The old `Closed` handler disposed a menu while WinForms was still completing its item-click path. Setup now uses an enabled-by-default Direct checkbox, a ComfyUI-only warning, and independent ComfyUI application/Python fields. Existing Direct runtimes and active-engine preferences survive updates; ComfyUI-only setup skips Direct runtime installation and preset-specific model checks.
- Removed the shortcut option and GG badge. Installation always consolidates the canonical PhotoCraft shortcuts. Caption controls draw centered minimize/close symbols. Tested real mouse messages and Space on the checkbox, plus real mouse input on both caption buttons, across all terminal states and the protected dev preview. Explorer open/cancel and child exit-code checks passed from an MTA host. Inspected source and bundled form captures at 100%/150%.
- Python: **213 tests, 201 passed, 12 skipped**, including five new installer transaction checks. Covered Direct-only preparation, both engines, ComfyUI-only without CUDA installation, validation before changes, and update reuse/preservation. Private CUDA dependency installation remains synthetic; no actual GPU installation or generation was performed.
- The complete candidate package passed isolated ComfyUI-only installation, both-engine configuration using an existing Direct interpreter inspected as metadata only, repeat update with settings/model sentinel preservation, and exact restoration of official editor binaries. Canonical shortcut behavior was tested in temporary shell locations. User editor, documents and GPU Python were unchanged.
- Local candidate: `dist/setup-rework-20261107/`; ZIP SHA-256 `4c87558b1526eba44e440611b7178aedd25160cce09db3a7b07a93ea476db850`. Published 0.9.9 assets are unchanged. Evidence: `.runtime/setup-rework-checks.json`, `setup-rework-integration.json`, `setup-rework-bundled-ui.log` and the source/bundled UI captures.

## GenGate 0.9.9 / PhotoCraft 0.21.0 - 2026-11-07

- Pinned official source `efb7ebd0c0dab1fc108ee4642aa47c22694271a8`; verified portable archive SHA-256 `93b4e90a0ba74cdbf61ce36e227128ed78f5a0e43f814aa71563b1bf46e8b6a4` and both original executables. Retained the official font and egui/winit revisions; built new editor/CLI deltas and verified exact forward reconstruction.
- Adapted Plugins menu/preference spelling and preserved the new status-bar progress behavior for placed files. Generated Studio command registration is idempotent across fresh and partial preparation, including grouped enabled arms. New synthetic regressions cover both changes. Prepared inputs from a fresh archive match all 2492 source inputs after text line-ending normalization; repeated preparation/formatting is unchanged.
- Python: **208 tests, 196 passed, 12 skipped**. Native unit suites: **3121 engine** (16 ignored), **5387 UI** (22 ignored), **216 application** (3 ignored), **6 CLI**. The new upstream stock-Preferences oracle initially omitted the extension's GenGate Settings row; both strict expected lists now include that row, preserving every native row and both separators. The entire UI suite was then repeated. All-target Clippy with warnings denied, HEIF, layer checks, WASM and adversarial command checks passed. Command identifiers are unchanged.
- Isolated packaged installation passed clean install, update, official-editor refresh/reapply, original restore and reinstall. A fresh 0.9.8 installation on official 0.20.2 migrated to 0.9.9 after replacing the editor with official 0.21.0: nondefault engine/workflow/LoRA settings, unrelated preferences and shared-model sentinel were preserved; uninstall restored the new official originals. Setup passed Explorer open/cancel, exit-code handling and completion-state rendering.
- Official MCP verified the final editor/CLI and packaged runtime with synthetic generation: native floating palette geometry/restart, Custom, no Seed UI, prompt input/Delete isolation, Neg, batch/references/recipes, Undo/Redo, native save/reopen (including the new shared native-format library), large reference and cancellation; active ComfyUI workflow transport and settings also passed. Screenshots were inspected. No checkpoints were opened or CUDA inference submitted; user editor/settings/models were not replaced.
- ZIP: **226,685,627 bytes**, SHA-256 `1af2d5bc12cf4ab8e8c0ea79933e7c8852e1ee425559187659c19aaceca0b54f`. Previous release assets remain unchanged.

Evidence: `.runtime/release099-final.json`, `release099-validation.json`, `release099-python.json`, `release099-fresh.json`, `release099-idempotency.json`, `release099-deliver.json` and the dedicated MCP/migration reports. Package: `dist/0.9.9/`.

## GenGate 0.9.8 / PhotoCraft 0.20.2 - 2026-11-05

- Pinned official source `7c12f647150f8e7b2e07718f7993b1fcaa57fefe`. Verified the portable archive SHA-256 and both original executables; generated new binary deltas with exact forward reconstruction. Retained the official 13-font input.
- Studio uses a native owned floating viewport. Custom opens X/Y/Save and displays the saved dimensions in bold. Removed the Seed button and dialog; internal seeds, layer metadata and recipe restoration remain supported. Existing audit fixes are included.
- Python: **204 tests, 192 passed, 12 skipped**. Native: **2872 engine**, **4911 UI** (21 ignored), **216 application** (3 ignored), **5 CLI**. All 47 focused Studio checks passed. Release Clippy for the touched crates/all targets with HEIF and warnings denied, layer checks, WASM and adversarial panic-hunt passed. Command identifiers are unchanged; the parity generator is not required for this change.
- The first publication CI run exposed Windows temporary-path aliases in three fault-injection callbacks: raw fixture paths did not match the installer's resolved targets, so the intended simulated write failures were never triggered. The callbacks now compare resolved paths. All 204 tests passed again with the temporary directory deliberately accessed through a junction; runtime files and the validated ZIP are unchanged. Evidence: `.runtime/release098-ci-paths.json`.
- Official MCP exercised the built editor/CLI with a private profile and synthetic backend: text input/Delete isolation, Neg, Custom dimensions, no Seed control, repeated generation retaining references, layer recipes, batches, undo/redo, native save/reopen, 24 MP references and cancellation. Floating geometry passed off-editor movement, collapse with LoRA browser, close/recreate, unavailable-monitor recovery, stable resize and editor restart. Dark/light captures were inspected. Custom-dialog open/save/cancel is covered by the rendered UI fixture. Physical dragging between monitors with different DPI remains a manual review item.
- Packaged interpreter passed isolated clean install, update, official-editor refresh/reapply, restore and reinstall. A real 0.9.7 package installed on the official 0.20.1 base then upgraded to 0.9.8 after replacing the editor with official 0.20.2: full settings and shared-model sentinel preserved; uninstall restored the 0.20.2 originals. Bundled frameless setup passed Explorer open/cancel, child exit codes, completion states and 100/150% rendering.
- Extended Studio initially rejected a fixture advertising another runtime identity; its driver now imports from `--runtime`. The workflow driver now routes clicks/screenshots to the floating viewport. Both passed using the packaged runtime; production identity checks remain intact.
- MCP validation waits for the first UI response before sending UI actions. It retries only a read that the bridge explicitly reports as not sent during startup authentication. Installation migration is checked on a fresh 0.9.7 fixture, not one whose uninstall already restored its original preferences.
- The initial full UI run lost its GPU device in one existing canvas-redraw test. That test and all 25 background-redraw tests passed separately; the full suite was then repeated without concurrent native MCP graphics checks. The final focused suite also covers the equivalent let-chain cleanup required by Clippy in Custom Save.
- Repeated prepare/format leaves all **2365 checked source inputs** unchanged. The previous 0.9.7 ZIP is unchanged. No model weights were opened, CUDA inference submitted or user installation replaced.
- ZIP: **222,613,458 bytes**, SHA-256 `ded576b55e7fbcd2180e71d5599e2e381f7c1a637db73385b68d9bd91db52195`. The user's PhotoCraft installation was not modified during release validation.

Evidence: `.runtime/release098-final.json`, `release098-validation.json`, `release098-extra.json`, `release098-all-ui.json`, `release098-deliver.json`, `release098-migration.json`, `release098-palette.json`, `release098-workflow-report.json` and `release098-idempotency.json`. Package: `dist/0.9.8/`.

## GenGate 0.9.7 / PhotoCraft 0.20.1 - 2026-11-03

- Pinned official PhotoCraft `v0.20.1` at `327c4cc82e737a3e0af7c147a477126d77525495`. Verified the Windows x64 portable archive against its published SHA-256, `e21ac903cf0477b05d8d1b6071f1f579b80f8ee9c8737a0b47b53948a17c5c73`, and registered both original executable hashes. The release uses the same pinned 13-font build input. Version 0.20.1 was published while the initial 0.19 adaptation was being verified; final binaries and package target 0.20.1.
- Preserved the pooled compositor buffers, native Move startup default, Remove composite-target guard and colour-channel sets. Preserved the shared PhotoCraft update-result dialog and the GenGate compatibility notice before offering the native updater. Fresh-source preparation converges after the documented two prepare/format passes; a further pass is unchanged, and all **2,220 source files** match the build inputs after normalizing line endings.
- **194 Python tests: 182 passed, 12 skipped.** New regressions distinguish successful/optional-warning/failed installation results and retain successful native installation after optional shortcut/model-discovery errors. CI exposed an assertion comparing Windows short/long spellings of the same temporary directory; the test now compares resolved paths. The quantized Embedding CPU regression passed from the source, packaged and installed runtime without opening checkpoints or initializing CUDA.
- Native unit suites passed **2,716 engine tests** (16 ignored) and **4,703 UI tests** (21 ignored). Application/CLI unit and integration suites passed **286 tests** (3 ignored). Formatting, release all-target Clippy with HEIF and warnings denied, dependency layering, WASM, command parity and the ignored adversarial panic-hunt test passed. Distributed editor/CLI builds are optimized with HEIF.
- Reproduced two defects in the previous Setup: Browse throws on an empty `Test-Path -LiteralPath` argument before opening the dialog; `Start-Process`/Refresh returns a null ExitCode for a successful synthetic child, causing the old UI to report failure. The new runner preserves exit code 0, waits for output flush and distinguishes actual failures and optional notes.
- The frameless installer uses custom dark controls and an owned STA Explorer dialog with a compatibility fallback. Its actual common-dialog implementation opened and cancelled successfully from STA and MTA callers; an empty initial path initializes without error. Synthetic children proved both exit codes 0/1, retained stderr diagnostics and Windows argument paths with spaces/trailing backslashes. UI hooks checked picker failure/recovery, Direct/ComfyUI field visibility and all four completion states. Ready/success/notes/failure screenshots and 100%/150% layouts were inspected. These local dialog checks ran on Windows 10; Windows 11-specific verification remains manual.
- Official PhotoCraft MCP verified Studio readiness, FIBO's image requirement, active graph changes, output batches/dimensions, masks, both prompt texts, LoRA recipes and native save/reopen/restore. Both live update transports reached GitHub and report the correct local versions. Studio/settings/update screenshots were inspected. The 0.19 candidate also showed the new compatibility warning on a real available-0.20.1 result before the final base was advanced.
- The ZIP passed CRC and all **2,523 manifest hashes**; its reconstructed editor/CLI match the tested candidate. The actual embedded interpreter passed install, repeated update, official-editor refresh/reapply, restore and reinstall on an isolated official 0.20.1 base with Unicode paths. The extracted package passed the installer-window checks too. Complete editor executables and model weights are excluded.
- Updated the local 0.18.0 / GenGate 0.9.6 overlay after a complete software/profile/runtime backup. Installed hashes match the candidate. Official MCP and the CPU regression passed against the installed runtime on a separate profile. Saved preferences (except the runtime path), all other profile files and metadata of **151 weight files** are unchanged. The test editor was closed.

Release archive: `GenGate-0.9.7-windows-x64-addon.zip`, **221,869,954 bytes**, SHA-256 `f88306fe2acd19c704ab0072ec2dd2865842538ca46a7867d4f1290c1b3a82db`.

Evidence: `.runtime/release097-native.json`, `.runtime/release097-extra-native.json`, `.runtime/release097-preparation.json`, `.runtime/release097-python.json`, `.runtime/release097-embedding-cpu.json`, `.runtime/release097-final-checks.json`, `.runtime/release097-package-cpu.json`, `.runtime/release097-setup-ui.json`, `.runtime/release097-updates-mcp.json`, `.runtime/release097-installed.json` and `.runtime/release097-post-install.json`. Automated checks use synthetic workers and CPU fixtures; real model inference is outside their scope.

## GenGate 0.9.6 / PhotoCraft 0.18.0 - 2026-11-01

- Pinned official PhotoCraft `v0.18.0` at `8a87a457abb43ac344deeb3fdb67541b91a72ff1`. Verified the Windows x64 portable archive against its published SHA-256, `2b4ff065e718fc9b44d9aee77b8215f8200c8fa962e0d9555c07dd4e987e11e9`, and registered both original executable hashes. The new portable archive has a flat layout.
- Adapted the changed native updater transport while preserving PhotoCraft's own transport and the independent GenGate check. Synthetic fixtures cover both 0.17 and 0.18, repeated preparation and refusing an unknown integration point. A clean-source/repeated-preparation check matches all **2,151 native source files** against the build inputs after normalizing Windows line endings.
- **190 Python tests: 178 passed, 12 skipped.** The tiny INT8 CPU Embedding regression passed with PyTorch 2.14.0+cu130, including the exact baseline failure and both inference-mode cases. No checkpoint was opened and CUDA remained uninitialized.
- Native unit tests passed: **2,500 engine tests**, with 16 ignored, and **4,507 UI tests**, with 21 ignored. These are complete unit-test runs for the two crates, not just the GenGate filter.
- Application/CLI unit and integration suites passed **267 tests**, with one ignored. Release all-target Clippy with HEIF and warnings denied passed, as did dependency layering and WASM checks for **24 crates**, including HEIF codecs.
- Optimized editor/CLI builds passed with HEIF. Official MCP checked service/model readiness, FIBO's source-image requirement, active workflow changes, batches and dimensions, layer masks, both prompt texts, LoRA recipes and native save/reopen/restore. Both live update transports reached GitHub and reported the correct versions. Studio, Advanced and update-window screenshots were inspected.
- The ZIP passed CRC and all **2,519 manifest hashes**; the installed/reconstructed binaries match the tested candidate. The embedded interpreter passed install, repeated update, official-editor refresh/reapply, original restore and reinstall on an isolated 0.18.0 base with Unicode paths. The CPU Embedding regression and seven local-transport/readiness regressions also passed from the packaged runtime. No complete editor or model weights are included.
- Upgraded a local 0.17.0 overlay to 0.18.0 / GenGate 0.9.6 after a complete application/profile/runtime backup. Installed-file hashes match the release candidate. Official MCP and the CPU regression passed against the installed runtime on an isolated profile; saved preferences (except the runtime path), all other profile files and metadata of all **151 weight files** remain unchanged. The test editor was closed after verification.

Release archive: `GenGate-0.9.6-windows-x64-addon.zip`, **220,467,798 bytes**, SHA-256 `fa996a8455cdc75a7c351ddf482055cd7898d9ba8438cdf8f824538037737c46`.

Evidence: `.runtime/release096-native.json`, `.runtime/release096-preparation.json`, `.runtime/release096-python.json`, `.runtime/release096-embedding-cpu.json`, `.runtime/release096-final-checks.json`, `.runtime/release096-package-cpu.json`, `.runtime/release096-updates-mcp.json`, `.runtime/release096-installed.json` and `.runtime/release096-post-install.json`. Automated checks use synthetic backends and CPU fixtures; real model inference is outside their scope.

## Direct startup timeout diagnostics - 2026-10-30

- The manual Start request returned HTTP 400 at 20:34:29 after approximately five minutes. The existing Direct worker had started at 16:18:43; no new worker was launched for this attempt. Its log contains no completed `/health` requests during the wait. Read-only checks later reached the same owned worker, with matching FIBO/components and `modelState: loaded`; the last retained user job reports `done`.
- The old probe discarded connection errors and readiness mismatch reasons. The precise historical transport failure cannot be recovered. A system proxy is enabled on this machine, but that alone does not establish it as the cause. A synthetic local proxy reproduces default urllib routing away from the worker when its bypass rule is unavailable.
- Follow-up: the user reports no sleep or VPN/proxy changes before the timeout. Repeating the installed host's manual `start` action at 21:22 succeeded in 61 ms and retained the same worker process/URL; no settings or generation request were sent. Six read-only health checks completed in 7-104 ms. The original stall is not currently reproducible.
- Shared local control/Direct JSON requests now explicitly bypass proxies. Readiness retains and logs connection failures, service/owner/model/component mismatches and worker dependency problems; repeated identical failures are logged once. A startup timeout includes its last reason, and a live but unreachable worker is described accurately without restarting it.
- **188 Python tests: 176 passed, 12 skipped.** New regressions cover real local HTTP proxy bypass, failed-check diagnostics, deduplicated logging, recovery and timeout handling without replacing a live worker. No real inference, CUDA initialization, model dependency changes or user-process restarts were performed.

Evidence: `.runtime/direct-startup-diagnosis.json` and `.runtime/direct-startup-tests.json` / `.log`. The local transport failure has recovered; verifying that proxy routing caused this particular incident remains open.

## Direct quantized Embedding transfer fix - 2026-10-30

- The installed worker reports `_apply(): Couldn't swap Embedding.weight`. Reproduced that exact failure on the existing **PyTorch 2.14.0+cu130**, using a 4x4 INT8 CPU Embedding with a weak reference. PyTorch's ordinary module conversion attempts a prohibited wrapper-tensor swap; the pinned model core's quantized Embedding did not have its own transfer implementation.
- Direct now gives the core's own generated quantized Embedding class the `_quantized_apply` path already used by its quantized Linear layers. Existing class-specific implementations and older factories are retained; repeated setup is idempotent. The adapter runs before checkpoint loading, only inside the private Direct process. Complete chained exceptions are logged before discarding a failed pipeline.
- **184 Python tests: 172 passed, 12 skipped.** New coverage proves argument forwarding, one-time adaptation, retaining upstream handlers/older factories and installing the adapter before checkpoint loaders. The standalone `scripts/quantized_embedding_smoke.py` proves the baseline failure and fixed CPU conversions with inference mode both enabled and disabled, plus offloading after leaving inference mode. Packed INT8 data, scales and ConvRot metadata remain intact. CUDA initialization is guarded against and remains false; no checkpoint is opened.
- The prepared local post-release package has **2,519 manifest files** and passed the same CPU regression from its own runtime. It reuses the release-tested 0.9.5 editor/CLI deltas. The public `v0.9.5` archive and tag are unchanged; that release explicitly lists the original failure as a known issue.

Evidence: `.runtime/fibo-python.log`, `.runtime/fibo-cpu.log`, `.runtime/fibo-package.json` and `.runtime/fibo-package-cpu.log`. Real model generation, image quality and GPU memory behavior remain untested.

## 0.9.5 Beta release - 2026-10-30

- Host, installer, Setup title and native update checker report **0.9.5**. The prepared native source differs from the previous validated candidate only in `gengate-version.txt`; published documentation now targets PhotoCraft 0.17.0 and describes active-graph workflows, negative prompts, edit steps and readiness states.
- **180 Python tests: 168 passed, 12 skipped.** Both native GenGate version-check tests and all **70 focused UI tests** passed again. Formatting, all-target Clippy with warnings denied, dependency layers, WASM and installer PowerShell parsing passed.
- The reported Direct FIBO `Embedding.weight` load failure is explicitly listed as a known issue. Its correction follows this release, separately from the validated release snapshot. No real model inference was run for publication.
- Optimized editor/CLI builds passed. Official MCP repeated Studio readiness and source-image cases, and both native update transports reached GitHub successfully; GenGate reports version 0.9.5. The release ZIP passed CRC and all **2,518 manifest hashes**: **218,898,180 bytes**, SHA-256 `8e5a2969c76d8b80d4c5a59d659b5a5e99eda6a5bad47c4b9ff51133d2c26102`.
- The bundled interpreter passed install, update, official-editor refresh, original restore and reinstall on the isolated official 0.17.0 base. Reconstructed editor/CLI hashes match the tested candidate. Evidence: `.runtime/release095-native.json`, `.runtime/release095-python.log`, `.runtime/release095-final-checks.json` and `.runtime/release095-updates-mcp.json`.

## Studio generation requirements and Direct readiness - 2026-10-29

- Confirmed the reported Studio case: Direct / FIBO 2.0 Edit Turbo with a prompt and no source image. FIBO is edit-only; Generate now explains the missing source in the footer and disabled-button tooltip. Automation exposes `generateEnabled` and `generateDisabledReason`. Qwen/FLUX text-only generation and ComfyUI graph requirements retain their existing behavior.
- Direct health separates service availability from `unloaded`, `loading`, `loaded` and `error` model-component states. Starting the service performs dependency/file checks; checkpoint loading remains inside the first generation job. Loaded components do not imply VRAM residency. Legacy worker responses explicitly leave the model state unknown.
- **180 lightweight Python tests: 168 passed, 12 skipped.** Synthetic worker HTTP checks prove health does not load a model, exercise loading/loaded/error transitions and cover the legacy response. No real weights, torch or CUDA model initialization were used.
- **70 focused native UI tests passed**, including the actual disabled Generate accessibility node, a visible source-image requirement, enabling after a synthetic source is added, Qwen text-only and ComfyUI graph behavior. Formatting, all-target Clippy with warnings denied, dependency layers and WASM checks passed.
- The optimized editor and CLI passed the focused official-MCP check on a separate profile with a synthetic health endpoint. Verified all four Direct model states, FIBO source add/remove, both text-only presets and empty-prompt ComfyUI graph mode. Inspected screenshots of the missing-source warning, enabled Generate and component-loaded status. No generation request was submitted.
- The local development ZIP passed CRC and all **2,518 manifest hashes**. Its bundled interpreter passed install, update, official-editor refresh, restore and reinstall on an isolated 0.17.0 editor. Archive: **218,897,403 bytes**, SHA-256 `adffa9777051e4b7fce6840a6166204055594a742f146da6bd4be3b30a64df1a`.
- Installed onto the existing local PhotoCraft 0.17.0 after the editor closed, using a full software/profile backup. The installed editor, CLI and runtime passed the same focused MCP scenarios on a separate profile. Native preferences and profile files are preserved apart from the new runtime path; all **151 weight files** retain their sizes/timestamps. Direct / FIBO remains selected. No model inference, external GPU-environment changes, commit, push or release publication was performed.

Evidence: `.runtime/readiness-python-final.log`, `.runtime/readiness-native.json`, `.runtime/readiness-final-checks.json`, `.runtime/readiness-installed.json`, `.runtime/readiness-post-install.json` and `.runtime/readiness-mcp-1793284552363552600/report.json`. Backup: `.runtime/readiness-user-backup-1793284426975372700`.

## PhotoCraft 0.17, update notices and marked ComfyUI loaders ? 2026-10-29

- Ported the native integration to official PhotoCraft **0.17.0**, pinned at `b8c3f3aa8e2918032cadc0e042664414a03be333`. Verified the official portable archive against its release digest and checksum list. Release builds use the matching immutable craft-fonts revision `b076417b5880bd4154bd22f00695b1d28c6bea83` (13 fonts).
- ComfyUI tool workflow fields are inside Advanced. Explicit component selections change only uniquely titled, supported loaders on a job's graph copy; Automatic keeps graph values. Source workflow files and the browser graph are preserved. Live ComfyUI filename choices are checked before queueing.
- Added native GenGate release checks and a compatibility notice before PhotoCraft's own updater. Automatic checks follow the editor preference; manual checks work independently. The real desktop transports reached GitHub successfully on a separate profile without starting either generation engine.
- **177 lightweight Python tests: 165 passed, 12 skipped** (11 optional dependency cases and one directory-link privilege case). New coverage checks source-layout round trips, runtime-settings recovery after an official editor refresh, isolated component replacement, unchanged unmarked loaders and failures before queueing. No checkpoint contents are read by component binding.
- Dedicated CPU-only ComfyUI passed actual IN/OUT pixel and mask transport, batches, both tool workflow files, edit steps and fresh active-graph snapshots. Native MCP on the candidate passed prompt/negative-prompt layer save, reopen and restore, active-graph changes and settings visibility. Captured 14 themes at two widths and inspected representative light/dark screenshots, expanded/collapsed Advanced, Direct settings and both update windows.
- The first complete native UI run found ten failures from newly enforced accessibility checks: existing GenGate fields lacked accessible names. Added associations with visible captions and explicit names for the compact batch and aspect controls. The complete rerun passed **2,373 engine and 4,234 UI tests**, with 33 ignored. Application binary tests, adversarial command checks, dependency layers, WebAssembly and parity also passed. Unit tests used unoptimized project crates with optimized dependencies; the distributed binaries use the optimized release build.
- All-target release clippy and the optimized editor/CLI build passed. Final-candidate MCP repeated Studio/layer and update checks. The unpublished package passed ZIP CRC, exact file list and all **2,518 hashes**; its actual embedded interpreter passed isolated install, update, official-editor refresh with preference recovery, restore and reinstall. The reconstructed editor and CLI match the final candidate.
- Installed locally after PhotoCraft was closed, with a full software and profile backup. Installed editor/CLI hashes match the candidate; all native preferences except the updated runtime path and all other profile files were preserved. The size and timestamp of each of the **151 model-weight files** remain unchanged. MCP repeated the Studio/layer checks on the installed binaries using a separate synthetic profile; the test editor was then closed. No real model inference, CUDA model initialization or GPU dependency changes were performed.
- Additional integration coverage: **291 engine tests passed, 6 ignored**; the UI run passed **127**, ignored 1 manual timing test and failed 7. All seven failures were rerun separately on both the integrated source and a clean official 0.17.0 checkout on this machine; each failed at the same assertion on the clean baseline. These are baseline or environment failures, with no demonstrated GenGate regression. Evidence: `.runtime/pc017-integration-engine.log`, `.runtime/pc017-integration-ui.log`, `.runtime/pc017-remaining-ui.log`, `.runtime/pc017-pristine-ui.json` and `.runtime/pc017-ui-comparison.json`.
- Application integration passed **13 editor and 50 CLI tests**. Evidence: `.runtime/pc017-integration-apps.json` and `.runtime/pc017-integration-apps.log`.

Local unpublished archive: `GenGate-0.9.4-windows-x64-addon.zip`, **219,726,239 bytes**, SHA-256 `904f3caab43155c1144677cc8b8f27792ccb7f499ea4c6890c7e2a2816768734`. The published 0.9.4 archive remains separate.

Evidence: `.runtime/pc017-native-gates.json`, `.runtime/pc017-python-final.log`, `.runtime/comfy-workflow-cpu-latest.json`, `.runtime/pc017-final-checks.json`, `.runtime/workflow-mcp-1793268412457882500/report.json` and `.runtime/addon-validation-1793268705537215300/report.json`, `.runtime/pc017-installed.json`, `.runtime/pc017-post-install.json` and `.runtime/workflow-mcp-1793269276417749700/report.json`.

## Negative prompts, edit steps and active ComfyUI graphs — 2026-10-28

- Added optional per-preset Constant LoRA edit steps (blank keeps defaults), the Studio Neg split, negative text transport and generated-layer round-trip/restore. OUT2 has no prompt input. Studio uses a fresh browser graph; native Ai Fill and Remove Brush have separate API workflow files.
- **166 lightweight tests: 155 passed, 11 dependency skips.** All **30 supplemental CPU tests passed**, including actual tiny-tensor sampler wiring with fake model parts, negative encoding, HTTP snapshot selection, JavaScript module execution, step overrides and native tool-file routing. No checkpoint was opened.
- Rebuilt pinned PhotoCraft 0.16.0 editor/CLI. **2,220 engine and 3,843 UI tests passed**, 32 intentionally ignored. Release build, all-target clippy with warnings denied, panic hunt, dependency layers and WASM checks passed.
- Dedicated CPU-only ComfyUI verified real IN/OUT pixels and masks, batches, separate tool files, the Edit Steps helper and fresh active-graph snapshots over its actual websocket/HTTP transport. The real frontend module was also executed with a mock app/API to prove it serializes current unsaved values without queueing another job.
- Official MCP on the final candidate verified the actual Neg button, hide/show text retention, layer metadata, native save/reopen/restore, changed active graph, source selection references and settings with blank/4 steps. Captured the split UI in 14 themes at 1100/1600 px; inspected representative light/dark and settings screenshots.
- The local unpublished package passed ZIP CRC, its exact file list and all **2,508 hashes**. Its bundled interpreter passed install, update, editor refresh/reapply, original restore and reinstall on an isolated official editor. Native outputs match the validated candidate. No real inference or GPU dependency changes were performed.
- After the user closed PhotoCraft, installed the editor/CLI, runtime and managed ComfyUI nodes with a complete software/profile backup. Installed hashes match the validated package. Official MCP repeated the UI and layer checks against the installed files on an isolated profile, then closed the test editor. Final verification preserved the saved preferences (apart from runtime path), all other profile files and metadata of all **151 weight files**; PhotoCraft remains closed.

Local archive: `GenGate-0.9.4-windows-x64-addon.zip`, **216,043,626 bytes**, SHA-256 `3d42472ab2c574d89238ae6ca9fc6e1a40cce1082ac93255570f0235381c19af`. The previously published 0.9.4 archive is retained separately.

Evidence: `.runtime/next-native-gates.json`, `.runtime/next-python-final.log`, `.runtime/next-cpu-tests-final.log`, `.runtime/comfy-workflow-cpu-latest.json`, `.runtime/workflow-mcp-1793210702670916700/report.json`, `.runtime/next-package.json` and `.runtime/addon-validation-1793211534942294200/report.json`.

Installation evidence: `.runtime/next-installed.json`, `.runtime/next-post-install.json` and `.runtime/workflow-mcp-1793212132379860200/report.json`.

## 0.9.4 release packaging — 2026-10-28

- Host, installer and Setup title report **0.9.4**. The add-on smoke checks the current source version rather than a hard-coded previous release.
- **157 Python tests: 149 passed, 8 dependency skips.** All installer PowerShell files parse. Native editor/CLI outputs are byte-identical to the build validated below; no Rust behavior changed for the version bump.
- The release ZIP passed CRC, its exact file list and all **2,505 manifest hashes**. Bundled host sources match the release source tree. No complete editor or model weights are included.
- The actual embedded interpreter passed the isolated official-0.16.0 install, update, editor-refresh/reapply, original restore and reinstall cycle, including paths with spaces and Cyrillic characters. Installed runtime/version and reconstructed native hashes were checked. No model inference or GPU dependency changes were performed.
- The 0.9.4 package contains only the freshly rebuilt and validated PhotoCraft 0.16.0 delta. Older-base packages remain in the 0.9.3 release; the README and release notes state this compatibility explicitly.

Archive: `GenGate-0.9.4-windows-x64-addon.zip`, **215,974,948 bytes**, SHA-256 `ca80e5cf49adb3891ea26d643c81b8172ee18b37b2b71cc47c1b90f3aa8432bb`.

Evidence: `.runtime/release094-python.log`, `.runtime/release094-package.json` and `.runtime/addon-validation-1793137336182019700/report.json`.

## Studio workflow controls and minimal IN contract — 2026-10-28

- Rechecked the official upstream release: PhotoCraft **0.16.0** remains latest. Rebuilt the editor and CLI against its pinned `b1794c6` source. This unpublished local package contains the newly rebuilt 0.16.0 delta; earlier published packages are retained separately.
- ComfyUI Studio has one file picker with the muted `workflow goes here` placeholder; Direct has no workflow row. IN exposes Studio values and individual reference/mask pairs. Models, encoders and VAE remain in the graph. Explorer adapters/strengths connect through `GenGate Apply LoRAs`; retained old API sockets migrate by name, and old canvas IN nodes require recreation.
- **157 lightweight Python tests: 149 passed, 8 skipped.** Five require tensor dependencies and three require NumPy. All **13 workflow/node tests** also passed in the existing ComfyUI Python, including NumPy pixel coverage and mocked LoRA application/validation without opening weights.
- Native coverage verifies **2,220 engine and 3,842 UI tests**, with 32 intentionally ignored cases. The full run initially found one preset model-switch fixture still using the default ComfyUI engine. After explicitly selecting Direct in that fixture, all 31 GenGate UI module tests passed on rerun; the other 3,841 UI cases had passed in the full run. Production behavior was unchanged by this test correction.
- Optimized release build, formatting, all-target clippy with warnings denied, adversarial-command panic hunt, dependency layers and WASM checks passed. Actual CPU-only ComfyUI image operations exercised IN/OUT transport with isolated temporary directories and no checkpoints.
- Official MCP on the final executable verified the single workflow field, Direct visibility, selection references, variable result sizes, batches, layer masks, recipe restore and native save/reopen. LoRA folder navigation, aliases, strengths and Direct/FIBO synthetic transport passed. Captured the new controls in 14 themes at 1100/1600 px and inspected representative light/dark screenshots. The Object Selection toolbar screenshot confirms the instruction is gone and the Explorer uses the native SVG folder icon.
- A synthetic 24 MP layer capture took 2.49 s while an inspect request returned in 36 ms. These measure image preparation and interface transport, not model inference. No real generation, checkpoint loading or GPU dependency changes were performed.
- The extracted add-on passed install, update, official-editor refresh, restore and reinstall using its bundled interpreter, including paths with spaces and Cyrillic characters. The final local ZIP passes CRC and all 2,505 manifest hashes; its 0.16.0 deltas and runtime code match the installer-tested package.
- Updated the existing local editor and separate GenGate runtime after a full software/profile backup. Installed editor/CLI and runtime hashes match the validated package. Saved preferences (apart from the new runtime path), layout and recovery files remain unchanged. Weight-file sizes/timestamps are unchanged; the unrelated LoRA Manager statistics JSON received a timestamp update during the session. Official MCP repeated the workflow checks against the installed executable/runtime using an isolated profile, then closed that editor.

Evidence: `.runtime/ui-polish-gates.json`, `.runtime/ui-polish-python.log`, `.runtime/comfy-workflow-cpu-latest.json`, `.runtime/workflow-mcp-1793126628782673700/report.json`, `.runtime/lora-smoke-latest.json`, `.runtime/addon-validation.json`, `.runtime/ui-polish-package.json`, `.runtime/ui-polish-installed.json` and `.runtime/workflow-mcp-1793127904946884800/report.json`.

## Floating prompt deletion and adaptive economy - 2026-10-23

- Floating Ai Fill prompts have a document-scoped text widget ID and explicit ownership of Backspace/Delete frames. A held key retains its text owner through a focus transition until release. A fresh canvas key after release still clears normally. Accumulated Clear autorepeats coalesce within one frame; separate key presses retain their order.
- Selection bounds and reusable-layer checks compare unchanged COW mask tiles across pixel-only edits instead of rescanning mask pixels. Changed selections and Undo/Redo invalidate the cached geometry.
- Economy mode remains off by default. Both rectangle sides at most 768 px retain every original pixel. Larger aligned rectangles use `max(0.5, sqrt(768 / longest_side))`, capped at half resolution from 3072 px. Model-grid padding is separate from uniformly resized content and is removed before restoration. Growing crops do not shrink the output around the 2x threshold.
- **128 Python tests: 123 passed, 5 tensor tests skipped.** Covers small-crop pixel identity, progressive sizes, <=2x bounds, monotonic threshold behavior, thin marks and removal of model-input padding.
- **1,924 engine and 3,270 UI tests passed**, 27 ignored and the same two upstream translation assertions excluded. New keyboard regressions cover 800 repeats with the pointer outside the prompt, deletion to empty, a focus transition during a hold, a fresh canvas delete after release, and separate presses versus autorepeat. Mask-cache coverage includes pixel edits, selection edits, Undo and deselection.
- Unit glue used opt-level 0 with optimized dependencies and 32 MiB test-thread stacks. The first unoptimized engine run exceeded Windows' default test stack in the existing `same_pixels_ignores_the_selection_but_not_layers` case; the complete run above passed with the explicit stack. Production binaries use the optimized release profile.
- The original user hang did not reproduce in baseline synthetic mouse-outside-prompt checks. The changes protect keyboard ownership and remove redundant mask work; this is not proof of the exact original hang cause. Baseline 24 MP canvas-delete checks were responsive with the optional bar both hidden and visible.
- Optimized release build, all-target clippy with warnings denied, dependency layers, WASM and the adversarial-command panic hunt passed. Official MCP verified the final executable: three pointer-outside deletion cases, full-resolution 2304x1824 fill, adaptive 1344x1056 fill, unchanged 576x480 small economy crop, preserved masks and Remove Tool. Screenshots were inspected in the Studio theme. A 24 MP native control check stayed responsive at 75-91 ms per Clear/inspect roundtrip; these are transport/UI measurements, not inference timings.
- Installed into the existing separate GenGate runtime and PhotoCraft 0.12.0, with a full profile/recovery and software backup. Model files, saved native preferences and appearance remained unchanged. The economy preference stayed off. The installed executable was reopened and its settings read back through MCP without starting an engine. Installed SHA-256: `43a5680661faf8064eee6ccd7b0521f8ecb34ab1e4e54e7c97ac4dbf1cc35c18`.
- The general `perf_scenarios` quick benchmark completed successfully after rerunning the limit-interrupted attempt. Its report remains in `.runtime/photocraft-source/target/perf/results.json`. No real generation, weight loading, CUDA model initialization or GPU-package changes were requested.

Evidence: `.runtime/backspace-economy-gates.json`, `.runtime/edit-resolution-smoke-latest.json`, `.runtime/backspace-economy-installed.json` and `.runtime/backspace-economy-live-check.json`.

## Native-resolution edits — 2026-10-22

- Removed the native edit transport's 768 px cap. The previously observed 2528×1696 crop is prepared and restored at 2528×1696 by default. Direct masked requests accept up to the existing 16 Mi pixel context limit; FLUX masked edits no longer inherit the full-workspace 2048 px side limit.
- Native selection-fill and Remove Tool context expands to multiples of 32 without moving source pixels or changing mask coverage. When canvas boundaries prevent expansion, edge padding is removed after inference. Wrong output dimensions are rejected instead of stretched.
- Added `reduceEditResolution` in Preferences > GenGate, off by default. Its checked mode expands context to multiples of 64, then reduces both axes by exactly two. Restoring removes padding and retains the original output mask. The full-generation workspace keeps its existing independent size controls.
- **125 Python tests: 120 passed, 5 tensor tests skipped.** New regressions cover exact pixel-coordinate retention, large crops, tiny masks, padding removal, checkbox types/defaults, the large Direct request path, FLUX's masked/full-workspace size distinction and full-rectangle HTTP output.
- **1,923 engine and 3,268 UI tests passed**, with 27 ignored and the same two previously documented upstream translation tests excluded. Native geometry regressions cover expansion, canvas-edge handling, both grid sizes and empty rectangles.
- Official MCP on the candidate PhotoCraft 0.12 build passed synthetic full-resolution selection fill (2304×1824), explicit reduction (1152×928 after extra alignment padding), unchanged selection bounds, unchanged pixels outside the mask, native preference persistence and Remove Tool integration. Both checkbox states were rendered and inspected in the Studio theme. No real model inference or weight loading was performed.
- Release build, engine/UI all-target clippy with warnings denied, dependency layers, WASM and the adversarial-command panic hunt passed. Checksum-bound editor/CLI deltas were reconstructed successfully from the verified official 0.12 base.
- Installed into the existing separate GenGate runtime and PhotoCraft 0.12.0 editor. The previous binaries, runtime files and complete profile/recovery data were backed up. Native preferences, appearance and shared model files were preserved; no model or GPU-package changes were made.
- Reopened the installed editor and read back Direct, FLUX 3 Image Klein, Automatic prompt upsampler and `reduceEditResolution=false` through its official MCP. Its document remains open and the UI responds. No real generation or engine startup was requested. Installed executable SHA-256: `ceacd95a5bc0d3b8026012930448355468cef64522419ea154adbafa97f5e4fe`.

Evidence: `.runtime/edit-resolution-native-gates.json`, `.runtime/edit-resolution-smoke-latest.json`, `.runtime/edit-resolution-installed.json` and `.runtime/edit-resolution-live-check.json`.

## Live FLUX prompt-upsample diagnosis — 2026-10-22

- Inspected the user's already-running job without launching inference. Its token count advanced from 53 to 161; image sampling had not started. The worker was active, rather than hung, at roughly 3.5 seconds per generated token. RTX 3060 VRAM use was 11,626/12,288 MiB.
- The selected 24.55 GiB H3 checkpoint declares `source_architecture=Qwen3-VL-32B-Instruct`, 50 retained language layers, `minimax_h3_lm_head=false` and `minimax_h3_final_norm=false`. The pinned core routes that architecture through its MiniMax H3 conditioning tokenizer/model, rather than the Qwen3.5 prompt-generation adapter. It is unsuitable for the prompt-upsample role.
- The supported Qwen3.5-9B W4A8 prompt upsampler already exists in the shared model folder (6.26 GiB). Only Safetensors headers and file sizes were read; no replacement download, model load or new generation was started.
- Added header validation that rejects known conditioning-only H3 exports before importing the model core, while retaining custom full-checkpoint support. Token callbacks now forward activity to the editor without treating the token ceiling as an image-sampling completion percentage.
- **116 Python tests: 111 passed, 5 tensor tests skipped.** Tests cover H3 rejection before core import, valid custom metadata, malformed headers, forwarded token activity, cancellation and progress-hook restoration. Synthetic worker tests do not use the user's GPU lease.
- At the user's request, cancelled only the live FLUX job, waited for acknowledgement and stopped its owned worker. PhotoCraft stayed open. Installed the Python repair and configured the generation service to use Automatic prompt-upsample selection without starting an engine. The user subsequently applied the matching native Preferences setting; its persisted value was verified during the resolution fix.

## Local engine isolation repair — 2026-10-22

- Confirmed a stale Gen Studio **0.5.0** host on port 8766. Sending current settings to its status route reproduced `Unknown engine setting: model, presets, textEncoder, vae` without inference.
- Generation now discovers only a runtime-specific endpoint with matching protocol, version, source fingerprint and installation path. Direct workers have private ports and host ownership IDs. Status is read-only and does not wait for a startup lock. Generator configuration preserves independent selection preferences.
- Direct generation and segmentation use separate processes and a cancellable cross-process GPU lease. Generation offloads before releasing it, including after errors; the selection worker acquires it before importing GPU dependencies. Crash-release, cancellation, incompatible hosts and wrong worker ownership have regression coverage.
- **115 Python tests: 110 passed, 5 tensor tests skipped.** Official MCP exercised the real installed PhotoCraft 0.12 executable with synthetic generation/selection workers: private host startup, Qwen → FLUX switching, an irregular selection on a 24 MP document, GPU queuing across documents, Use selection and prompt editing. Screenshot inspected.
- The Python repair is installed into the existing GenGate runtime with a backup. Native editor/CLI, layout and model files are unchanged. Direct was restored at the user's request; FLUX and the selected YOLO/SAM settings were retained. A second MCP check against the repaired installed runtime captured a large selection and entered English/Unicode text successfully.
- Windows recorded the reported incident as Application Hang (event 1002), not a native panic. The original hang was not reproduced; its precise cause and real GPU memory behavior remain unverified. No real inference, weight loading, CUDA initialization or GPU package changes were performed.

Reproduce the synthetic integration check with `scripts/photocraft_process_isolation_smoke.py --exe <photocraft.exe> --cli <photocraft-cli.exe>`.

## 0.9.1 add-on — 2026-10-22 (local, not published)

- **100 Python tests: 95 passed, 5 tensor tests skipped.** Includes real BSDIFF reconstruction on synthetic binaries, repeat install, supported refresh, unknown upstream updates, verified original restore, failed-write rollback and interrupted-transaction recovery.
- The add-on contains no complete PhotoCraft editor or CLI. Deltas reconstruct the exact previously validated native outputs from the hash-verified official 0.8.2 Windows x64 binaries. Native behaviour and appearance are unchanged; this is not a port to 0.12.0.
- The extracted ZIP was installed by its actual embedded Python onto an isolated official editor in a path with spaces and Cyrillic characters. First install, update, supported-editor refresh/reapply, uninstall and reinstall passed. Native preferences and original editor hashes were preserved/restored; shared model folders were not populated or copied.
- Official MCP on the patched, installed editor passed Settings, Qwen and FLUX workspaces, startup/progress/queue feedback, and segmentation with synthetic workers. No real generation, CUDA initialization or model-weight load was requested.
- PowerShell entry points parse; the new Setup host-selection row was rendered and inspected. Existing GPU Python is inspected as metadata only. Installing a fresh GPU software runtime was not repeated.
- Live migration: GenGate software installed into `D:\Programs\GenGate`, patch applied to the existing official `D:\Programs\PhotoCraft` 0.8.2, and the newest user preferences/layout migrated with a separate backup. Both native binary hashes match the validated GenGate build. Desktop GenGate launcher points to this installation; the legacy PhotoCraft shortcut now points to the normal editor path. Previous standalone files are retained. Shared model sizes/timestamps are unchanged; the old idle lightweight host was stopped and no replacement engine was started.
- Unknown editor versions fail before install/download and are never replaced by an older build. The launcher opens ordinary PhotoCraft with a compatibility notice when no supported patch exists. Uninstall retains externally updated editor files and keeps software/recovery backups for manual removal.

Reproduce the isolated distribution test with `scripts/photocraft_addon_smoke.py --archive <add-on.zip> --original <official-exe-folder> --gpu-python <existing-python.exe>`. GPU Python is inspected, not used for inference.

## 0.9.0 beta — 2026-10-22

- Python: **88 tests, 83 passed, 5 tensor tests skipped** in the lightweight host.
- The native editor and matching CLI reuse the validated preset/LoRA build: baseline 1,464 engine / 2,344 UI tests passed, followed by 6 engine, 9 Preferences UI and 8 GenGate UI regression tests on the final changes. Clippy, layering, WebAssembly, parity and panic checks passed; two known upstream localization failures remain excluded. No native behavior changed for the release version bump.
- Windows ZIP CRC and all **2,374 manifest files** verified after extraction. Packaged Python sources match this repository; host and installer both report **0.9.0**. No model weights are bundled, and the lightweight Python has no torch.
- Real installer checks: fresh installation, upgrade from published 0.8, legacy encoder/VAE migration, and a second update with both presets and Constant LoRA strengths. Startup policies, unrelated preferences, previous executables and profile backups are retained. Paths with spaces and Cyrillic characters work.
- ComfyUI setup was exercised against an isolated fixture: missing LanPaint is rejected before installation unless enabled; its bundled source installs correctly, and existing custom-node files survive updates. No ComfyUI server was started.
- The graphical Setup form and temporary Windows shortcut were checked. Shared CUDA Python package metadata and selected model-file sizes/timestamps are unchanged.
- Official MCP checks ran against the **installed beta and bundled runtime**: settings discovery/persistence/cancel, Qwen and FLUX workspaces, startup/progress/queue feedback, and the independent segmentation tools. All passed with synthetic pixels and workers. The setup window was inspected visually.
- Real inference, model quality, performance and GPU memory use were not tested. The separate CUDA runtime download was not repeated; its private-copy/install-target behavior has a regression test, while actual installation checks reused the existing CUDA Python.

Archive: `PhotoCraft-GenGate-0.9.0-windows-x64.zip`, **147,294,289 bytes**, SHA-256 `bb83ce7ae48ae242f31a1179310a04af89bd1346a2585d8a3fa3f47617ee44d3`.

Editor SHA-256: `479abde62cf0aa95635d961346a747b00be60b400caeae46faf1e782816d6482`. Compiled defaults are neutral; installation writes machine-specific paths into the separate runtime/profile.

## 0.6.1-alpha.1

Release checks on Windows x64, 2026-10-16. **No real generation, model download, model loading or CUDA inference was performed.** Test documents contain synthetic pixels only.

| Check | Result |
| --- | --- |
| Host, image/mask transport, lifecycle, model discovery and installer unit tests | 41 tests: 38 passed; three tensor tests skipped in the lightweight host |
| Direct inpaint component tests using the installed engine Python, tiny CPU tensors and fake model parts | All six passed; CUDA initialization explicitly forbidden |
| Native PhotoCraft engine library suite | 1,454 passed, 13 ignored, no failures |
| New installed-defaults regression checks | Covered inside the native suite: missing, malformed, non-object, oversized and BOM-prefixed settings |
| Native engine clippy, all targets, warnings denied | Passed |
| Engine WASM check | Passed; existing dead-code warning for native status bookkeeping on WASM |
| Native editor + matching official MCP CLI release build | Passed |
| Bundled embedded CPython 3.13.16 and host imports | Passed, with no torch installed in the host |
| Windows setup form construction and rendering; shortcut creation with spaces and an apostrophe in the path | Passed in isolated test folders |
| Extracted ZIP integrity and per-file manifest | Passed |
| Actual installation from the extracted ZIP using an existing CUDA Python | Passed in a new test folder; no shortcuts or external services changed |
| ComfyUI setup/update and optional LanPaint copy | Passed against a temporary fake ComfyUI folder; no server started |
| First editor launch with no preferences | Passed: adjacent install settings supply the correct runtime, engine and model source without engine startup |
| Selection fill through the installed editor, installed host and official MCP, using an isolated synthetic backend | Passed: floating prompt bar, Properties variants, prompt restoration, mask/layer output, Undo/Redo and native-format persistence |
| Remove / queue feedback through the installed editor and installed host, using an isolated synthetic backend | Passed: startup feedback, persistent masks, FIFO, waiting cancellation and progress controls |
| GitHub Actions Windows host tests and PowerShell parsing | Passed |

Model files used by installation checks are tiny sentinel fixtures, never actual checkpoints. Original user editor, ComfyUI and engine processes remain untouched. Test subprocesses use separate profiles and isolated HTTP ports.

The native UI integration also has earlier synthetic coverage; its entire upstream UI suite was not rerun for this installer change. Two unrelated localization assertions in the pinned upstream suite were previously known to fail (Turkish New Document “8 bit” and Hungarian “Enable animations”).

Real neural output quality, VRAM/RAM requirements, inference timing and hardware compatibility remain unverified. The optional fresh CUDA dependency-download path is supplied but was not exercised by downloading a second GPU environment during these checks; installation validation reused the existing CUDA Python. This alpha does not claim those checks have passed.


## 0.7.0-alpha.1 workspace — validation, 2026-10-19

The release uses the tested native binary. The installed review binary was checked through the official MCP bridge with a synthetic backend; no real model generation, weight download or CUDA inference was performed.

| Check | Result |
| --- | --- |
| Lightweight host suite | 49 tests: 44 passed, five tensor tests skipped in this environment |
| Tiny CPU inpainting and full-generation sampling with fake model parts | All eight passed, with CUDA initialization forbidden |
| Native engine library | 1,457 passed, 13 ignored |
| Native UI library | 2,329 passed, 11 ignored; the two previously known translation failures were explicitly excluded |
| Final Gen Studio UI regressions after the last layout changes | All 15 passed: asynchronous selection capture, reference drag insertion, settings visibility, stable window height, and selection-bar suppression/restoration |
| Engine and UI clippy, all targets, warnings denied | Passed |
| Layer checks, generated menu parity, full WASM checks and adversarial command panic hunt | Passed; WASM retains the existing unused native-bookkeeping warning |
| Fresh-source preparer and locked metadata | Passed, including repeat application after formatting |
| Installed editor + matching CLI + official MCP | Passed: no-document text generation, two-result batch, unsaved new documents, selection capture, ten reference slots, chip renumbering, 2k sizing, monospaced prompt, component discovery and cancellation |
| 24 MP synthetic reference, prepared as 1024 × 683 | 0.294 s including transport/polling; UI inspection answered in 0.019 s while loading |
| Existing GPU Python and actual shared model paths | Dependencies and default filenames found without importing torch or reading weights |

The reference-preparation path is new, so there is no earlier implementation timing for comparison. The 24 MP timing is a local synthetic measurement, not an inference or hardware benchmark. Review screenshots and the detailed MCP report are under `.runtime/photocraft-studio-smoke`.

The excluded upstream translation assertions are Turkish New Document “8 bit” and Hungarian “Enable animations”. No new failures remain. Real output quality, generation time and GPU memory use are still unverified.

Review executable SHA-256: `2eca83201e853ce593cd2a0de2019d6a87be9d3f479d0c0fbde01f061a8db2ab`.


## Follow-up UI review after 0.7.0-alpha.1

The working 0.7 workspace was committed as `ad28820`, pushed, and published as `v0.7.0-alpha.1` before these UI changes. GitHub reports the same SHA-256 as the locally verified Windows ZIP: `15038667a648f2fbdb640e92861d7a19e7b92e3de5e294be848228862439bae3`.

The next UI changes remain local: a separate Settings window/menu, grouped image count, theme-accent Generate, t2i aspect ratios, font button, selection action inside the empty reference, file-hover outlines, and adaptive canvas/prompt sizes. Long prompts scroll within the prompt field.

- All 19 Gen Studio UI tests passed, including pointer resizing of the actual window, reference drag insertion, font/counter button clicks, conditional controls, and a long multiline prompt.
- Full UI library: 2,333 passed, 11 ignored. The same two known upstream translation assertions were explicitly excluded.
- Engine and UI all-target clippy with warnings denied passed.
- Offscreen fixtures cover all 12 themes at 720 × 460 and 1200 × 800, plus file-hover outlines. The full Studio image and both theme contact sheets were visually inspected. Generate labels meet a 4.5:1 contrast check against the theme accent.
- Fresh-source integration applies repeatedly after formatting; locked dependency metadata resolves.

The native editor and matching CLI release build, layering checks, menu parity, full WASM checks and adversarial command panic hunt passed. WASM retains the same existing unused native-bookkeeping warning.

The installed executable passed the full official MCP workflow against an isolated synthetic server: 9:16 / 2k text generation transport, batches, selection capture, ten reference slots, reference prompt chips, font mode, separate Settings, component discovery and cancellation. A 24 MP synthetic reference was prepared in 0.357 s, with UI inspection answering in 0.012 s during loading. These are local transport/preparation measurements while compiling, not inference benchmarks or a controlled performance comparison.

Installed review executable SHA-256: `e9b7e396cce4149a6eaeaf7d6a423aa7672742922d493f154e166a30cfa1dab7`. The desktop Review shortcut points at the new executable and a separate profile copied from the previous Review installation. Existing running user instances were preserved. Reports: `.runtime/studio-ui-final-checks.json` and `.runtime/photocraft-studio-smoke/report.json`.

No real model generation, weight download/copy or CUDA inference was performed.


## Preferences, generated layers and pixel alignment - local review, 2026-10-20

The current local changes align the prompt/control row, move all Studio settings into the native Preferences working copy, and import full-generation outputs as new layers with persistent creation prompts. Empty references receive the generated image; requests without a source document create a document with only the output layers. The published alpha has not been replaced by this review.

- Lightweight host: 53 tests, 48 passed and five tensor tests skipped. Both Direct polling and the native Studio transport recover from a simulated read timeout without resubmitting the job; cancellation and bounded failure remain covered.
- Native engine library: 1,458 passed, 13 ignored. Coverage includes prompt metadata through native and PSD round trips, atomic batch Undo/Redo, and retaining the original destination after a tab switch.
- Native UI library: 2,334 passed, 11 ignored. The same two upstream translation assertions were excluded (Turkish New Document bit-depth label and Hungarian Enable animations).
- All 20 Gen Studio UI tests passed. Geometry checks cover all 12 themes at small and large sizes: equal 8-point gaps, aligned prompt/Generate right edges, aligned control heights/bottom edges, and an unchanged footer during resizing. The native Preferences tab checks deferred Apply/Cancel behavior, separate model/engine controls and initially collapsed Advanced settings.
- Engine/UI all-target clippy passed with warnings denied.
- Reapplying the integration to pinned fresh sources after formatting preserves the normalized source and locked dependency metadata.

The broader integration run reached two failures in PhotoCraft's unmodified `arbitrary_rotation_preview` fixture: its assertion that the GPU canvas is active fails before the rotation behavior is exercised. One failure also reproduces in isolation. The successful library/Gen Studio checks do not establish that this GPU integration suite passes in this environment. Its output is retained in `.runtime/studio-layers-tests.log` and `.runtime/studio-layers-rotation-isolated.log`.

No real model generation, weight download/copy, or CUDA inference was performed. The owned idle local engine/service was stopped to make the polling fix take effect on the next request; user editor processes were preserved.

The installed editor and matching CLI passed the official MCP workflow against an isolated synthetic backend. It covers one-layer no-document generation, new layers in an existing document without a selection, batches and Undo/Redo, selection/reference inputs, creation-prompt inspection and native-format reopening, the generated reference surviving Studio reopening, Preferences with Advanced collapsed/expanded, catalog discovery and cancellation. Native screenshots of the aligned workspace, generated reference, layer Properties prompt and both Preferences states were visually inspected.

A 24 MP synthetic reference was reduced to 1024 x 683 in 0.260 s; UI inspection answered in 0.006 s during loading. This is a local preparation/transport measurement while compiling, not an inference benchmark.

The native release build, dependency-layer check, generated menu parity and full WASM check passed. The existing WASM unused native-bookkeeping warning remains. Installed executable SHA-256: `751779783055ab22cc6aa8c2e474a8610db5da11206a364e310343f2745e6ae3`. Reports are in `.runtime/studio-layers-final-checks.json` and `.runtime/photocraft-studio-smoke/report.json`.

The final adversarial-command panic hunt passed. The desktop **PhotoCraft Gen Studio Review** shortcut now launches `D:/Programs/PhotoCraft/GenStudioReviewLayers/photocraft.exe`, with a separate profile copied from the previous Review installation. The copied model/engine settings match the previous profile; the real model directory is used in place. The shortcut's earlier target is backed up locally. Current changes remain uncommitted and unpublished.

## 2026-10-20: FLUX 3 Image Klein, local review

- Added model-aware settings/discovery, Direct worker identity and dispatch, and a ComfyUI 0.41.3+ adapter. The distilled INT8 ConvRot pipeline uses 16 Euler/simple steps, CFG=1 and BFL workflow alpha=16 with the Flux2 128-channel /16 latent grid.
- Added the official Qwen3.5-9B prompt upsampler and original BFL Apache-2.0 templates. Direct releases the LLM before loading the image pipeline; a bounded one-caption cache reuses deterministic top-k=1 expansion across batch seeds. Cache identity includes prompt, ordered pixels and output dimensions.
- Both Qwen and FLUX3 support ten references. Native header/labels/chips follow the selected model; Klein uses `<ref_image_0>` through `<ref_image_9>`. Model switches migrate recognized chips and reference removal renumbers them by identity. Component catalog cache keys include the model. Text encoder/VAE reset to Automatic when the model changes.
- Qwen keeps its original model-library pin. Klein uses ComfyUI v0.41.3 revision 8713616fcc321624e306bbd36be5906203dcb0dc and a private comfy-kitchen 0.2.37 / comfy-aimdo 0.5.6 overlay. The user's existing GPU Python and ComfyUI packages were not upgraded. A real-interpreter readiness check imported no torch and reported only the currently incomplete model download.
- Host suite: 70 tests, 65 passed and five torch-dependent tests skipped. All 17 new Flux/download tests passed. One full-suite attempt had a Windows loopback WinError 10053 after a cancellation endpoint logged HTTP 200; the isolated cancellation test and the subsequent complete suite passed. Original failure log retained in .runtime/flux3-python-tests-socket-abort.log.
- Native targeted tests: 19 engine + 22 UI passed. Clippy all targets with -D warnings, release build, layers, menu parity (633/633), complete WASM and adversarial panic hunt passed. The previously documented WASM native-bookkeeping dead-code warning remains. The broader GPU/localization baseline tests listed above were not rerun for this change.
- Installed executable and matching CLI passed the official MCP suite with isolated synthetic backends for BOTH model choices: text-only/new-document generation, existing-document layers, batches/Undo/Redo, selection and ten references, correct compiled chips, persistent source prompts and selected-model metadata, native-format reopening, generated main reference, Preferences component discovery and cancellation. Screenshots of the Klein workspace and Preferences were visually inspected. A 24 MP reference took 0.258 s with a 0.006 s UI response; this is a preparation measurement, not inference.
- Review installed at D:/Programs/PhotoCraft/GenStudioReviewFlux3, copied from the previous Review profile. Desktop PhotoCraft Gen Studio Review shortcut updated. Executable SHA-256: 9d6a323ae462c96b84445389678c6744147e5820fb2c3fc8d496504dc829f218. The previous running editor and documents were preserved. Main settings still point at the user's existing shared Models folder; no weights were copied between engines.
- Explicit background download PID recorded in .runtime/flux3-download-pid.txt. Manifest pins a public mirror whose four file hashes/sizes match BFL revision feef60b0aaf63a4773ace96636ebbcf43b881312. The 5.83 GB INT8 image model has completed and passed its SHA-256 check; the text encoder is downloading, with VAE and W4A8 upsampler queued (17.75 GB total). Partial files remain undiscoverable until verification. Live progress: .runtime/flux3-download.json.
- No real model inference, weight interpretation or CUDA initialization was performed. Image quality, VRAM/RAM use and inference speed remain unverified at the user's request. Changes are local/uncommitted; the published alpha ZIP is unchanged.

Evidence: .runtime/flux3-final-checks.json, .runtime/photocraft-flux3-smoke/report.json and .runtime/photocraft-studio-smoke/report.json.


## 2026-10-21 - GenGate 0.8.0-alpha.1

GenGate replaces the public Gen Studio name while retaining profile keys, command IDs and layer metadata. The workspace has a left-aligned model title and a reserved tool row. Use selection is available over a populated main reference. Native Preferences is named GenGate Settings.

Independent Direct segmentation adds YOLO-World S/M/L plus SAM3, Subject/Sky/Remove Background routing and the Object Selection Ai Select rectangle gesture. Default S and SAM3 downloads completed and passed their manifest SHA-256 checks. No model weights are included in source or the release archive.

- Lightweight Python suite: 79 total, 74 passed, five tensor tests skipped; no torch in the host environment.
- Native engine library: 1,463 passed, 13 ignored. New cases cover ROI clipping, mask coordinates, empty results, color/depth capture and nondestructive mask Undo/Redo.
- Workspace/UI group: 22 passed, including populated-reference selection access and all-theme layout checks. Segmentation gesture/control group: three passed.
- Full native UI library: 2,339 passed, 11 ignored, two unchanged upstream localization failures: new_doc_ui::tests::new_document_depth_labels_and_tooltips_are_translated (Turkish 8 bit), prefs_ui::tests::preference_labels_are_translated (Hungarian Enable animations). No new failures.
- Engine/UI clippy all-targets with warnings denied passed. Source preparation was run twice with identical resulting content, including localization catalogs and command registrations.

Real generation and segmentation inference remain deliberately excluded. CUDA capability, actual model quality, memory peaks and speed are not validated by synthetic tests.

During the final host run, the earlier Windows queued-cancellation socket abort reproduced. The Studio cancel route left its small POST body unread; Windows could reset the HTTP/1.0 socket after the server logged HTTP 200. It now drains a bounded body before acquiring the jobs lock. A regression checks full consumption, oversized bodies and truncation; the final 79-test host run passed. This does not retry generation submissions.

Final title correction: the caption uses an explicitly left-to-right header layout. A new regression checks its left edge and live model changes. The final UI groups pass 22 workspace + four title/segmentation tests; the complete UI library passes 2,340 tests with 11 ignored and the same two upstream translation assertions explicitly excluded. Final engine/UI clippy and wasm checks pass; menu parity is 633/633 and the adversarial command test passes.

Both generative families pass official-MCP smoke checks on the final release executable, including a real UI click on Use selection over a loaded reference. Independent segmentation passes synthetic Direct-worker tests at 8/16/32-bit depth: Subject, Sky, rectangle-limited Object Selection, add/subtract/intersect, real tool click suppression, layer masks, Undo/Redo, cancellation and failure preservation. A 24 MP native capture/transport/mask-mapping check takes 3.64 s, with a 15 ms UI response; these are synthetic transport timings, not inference measurements. Workspace, Preferences and Object Selection screenshots were inspected visually.

Windows archive: PhotoCraft-GenGate-0.8.0-alpha.1-windows-x64.zip, 147244499 bytes, SHA-256 455d7f232869cb6e69c3004a1ca3f323a657acf629b94049edb24ec13df94d21. Executable SHA-256 bfffe235dc49c392376cf104139802056f22b89887838770a66cb83aef2d1fd1. ZIP CRC, per-file manifest and neutral compiled defaults pass. All 33 bundled host/installer source files match the repository. The extracted installer creates a separate GenGate installation and shortcuts using the existing CUDA Python and shared models, without loading weights; the old editor remains running.

The installed executable and its bundled embedded-Python runtime also pass both Qwen and Klein MCP regressions using --runtime <installed runtime>. This verifies the extracted release independently of the development host environment. The local GenGate profile retains FLUX 3 Image Klein, the existing shared model source and first-request startup.

## 2026-10-22 - PhotoCraft 0.12.0 and one PhotoCraft launcher

Ported the native overlay to official PhotoCraft v0.12.0, commit `6a2d027ee2e7ca12afd248544ed2262b0fa078dd`. The shared shell-command catalog, per-tool sampling flags, fallible Remove footprint, Properties panel and Object Finder gesture hooks now follow the new host. The selection prompt bar is hidden during Free Transform. Preferences sections scroll within their fixed-width column so the extra GenGate section does not prevent resizing.

- Lightweight Python suite: 103 tests, 98 passed and five tensor tests skipped.
- Native engine: 1,921 passed, 14 ignored. Native UI: 3,268 passed, 13 ignored, with the two previously documented upstream translation tests explicitly excluded. Initial integration failures were fixed and the full libraries rerun successfully. UI tests used an unoptimized UI crate with optimized dependencies; the shipped application is a release build.
- Engine/UI all-target clippy with warnings denied, dependency layers and the full WASM check passed. Menu parity regeneration passed at 633/633 live entries; the adversarial-command panic hunt also passed.
- The final release binaries passed all five synthetic official-MCP workflows: Preferences, Qwen Studio, FLUX Studio, queued fill feedback and segmentation. Native screenshots were visually inspected.
- The official release's four embedded `craft-fonts` assets were verified by SHA-256 and checked for byte-for-byte inclusion in both rebuilt executables. Original OFL notices are retained in the add-on.
- The extracted add-on passed installation, update, supported editor refresh/reapplication, restore and reinstall against an isolated official 0.12.0 editor, including Unicode paths. The package contains no complete PhotoCraft executable or model weights.

Installed the validated overlay on `D:/Programs/PhotoCraft`, with the separate runtime under `D:/Programs/GenGate`. Native preferences outside GenGate, the appearance file and all model file sizes/timestamps were unchanged by installation. The active preset remains Qwen Image 2.1, Direct with first-request startup, using the existing shared model directory and GPU Python.

Start and Desktop each contain one **PhotoCraft** shortcut to the same compatibility-checking launcher. Obsolete editor shortcuts are backed up outside Start/Desktop. `Get-StartApps` reports one PhotoCraft. Launching the actual Start shortcut opened PhotoCraft 0.12.0 and its installed GenGate panel with the expected runtime. The empty QA instance was closed gracefully; the same shortcut then opened a normal, responsive PhotoCraft instance for review.

Installed editor SHA-256: `c03eb01dc6140bbb68ec474032cabb17682b6f0e594cbc11643748dfafbcc7fc`. Local add-on ZIP: `GenGate-0.9.1-windows-x64-addon.zip`, 178,850,392 bytes, SHA-256 `0c09583249e56f532d7406a2919abc90aabd8baba658fa896512344dc6feead4`. No commit, push, public release, real inference, shared GPU Python change or model download/copy was performed.

Evidence: `.runtime/photocraft012-gates.json`, `.runtime/native012-mcp.json`, `.runtime/candidate012.json`, `.runtime/addon012-live-install.json` and `.runtime/shortcut012-validation/report.json`.

## 2026-10-23 - NN Switch and floating prompt hang

Reproduced the real hang in an isolated copy of the installed 0.12.0 editor,
without loading a model. CDB captured the main thread blocked inside
`DefWindowProc(WM_INPUTLANGCHANGEREQUEST)`; Windows wait-chain traversal identified
the target as the process's `wgpu-hal WGL Instance Thread`. That thread was parked
in its shutdown-channel receive, without pumping its hidden window. A DX12-only
diagnostic launch accepted both NN Switch commands. The previous synthetic
Backspace checks had not exercised this external layout-change message.

The source preparer now avoids initializing unused GL for Automatic on Windows
when native DX12 adapters exist, retaining Vulkan on non-Intel hardware and the
Intel DX12 safeguard. Explicit graphics choices and GL-only fallback are preserved.
This fixes PhotoCraft startup; NN Switch's source, running process and saved
hotkeys do not need changing.

- Host suite: 129 tests, 124 passed, five tensor-dependent tests skipped.
- Desktop application: 162 tests passed, one ignored, including the new graphics
  initialization regression. Release build, all-target clippy with warnings denied
  and dependency layers passed. Engine/UI/commands were unchanged in this fix.
- Real NN Switch plus official MCP: five Last written word cycles and five
  Selected text cycles, each English-to-Russian and back. Eight Backspace presses
  per cycle with the pointer outside the prompt left document data unchanged.
  Automatic rendering was used without a backend override; screenshots inspected.
- No inference, model downloads, shared Python changes or NN Switch reinstall.

Evidence: `.runtime/nn-gates.json`, `.runtime/nn-python-tests.log`,
`.runtime/layout-smoke-latest.json`, `.runtime/nn-photocraft-main.txt` and
`.runtime/nn-photocraft-input-thread.txt`.

Installed through the existing separate add-on's verified delta/transaction path;
editor SHA-256 `5be435fa67c3c166f7ba2f984e112a81c277670edd19510a4b885d26ea2cd4a9`.
The installed editor passed another three cycles of each NN Switch mode in both
directions, with the same Backspace and document-preservation checks. The launcher
recognizes the updated patch. Native preferences, appearance and model file
sizes/timestamps were preserved; the previous installation/profile were backed up.
Evidence: `.runtime/nn-installed.json` and `.runtime/layout-smoke-latest.json`.

## 2026-10-23 - FIBO Edit Turbo and Studio LoRAs

Added the FIBO 2.0 Edit Turbo preset, its own component profile and isolated Direct
library, plus the stock-node Comfy workflow. Discovery excludes Dev checkpoints.
The INT8 Turbo model finished downloading and all three component hashes match
the pinned manifest; the existing FLUX encoder and VAE were reused. Metadata-only
readiness passed without importing Torch or loading weights.

The separate LoRA browser navigates only inside the chosen `models/loras`, edits
strengths, aliases and trigger words, and appends triggers by name click or drag.
Studio adapters are independent of Constant LoRA. Portable adapter paths and
strengths survive native and PSD layer-metadata round trips; older metadata
defaults to an empty adapter list. Generated-layer drops restore the finished
image and recipe. Ordinary-layer drops set the image and clear prompt/adapters.
Drops into extra reference slots preserve the active recipe.

- Python: 137 tests, 132 passed and five tensor-dependent skips. Includes Turbo
  discovery, escaped paths, separate adapter stacks and synthetic FIBO sampling.
- Native engine: 1,926 passed, 14 ignored. Full UI: 3,274 passed, 13 ignored,
  with the same two documented upstream localization assertions excluded.
- Official MCP with a synthetic host checks real UI clicks, folder navigation,
  aliases/triggers, Save state, adapter forwarding, document save/reopen, layer
  restoration, missing-folder handling and the FIBO reference syntax/limit.
  The native UI suite also drags from the actual Layers panel and verifies that
  the layer is imported into GenGate rather than reordered in the document.
- On the optimized candidate, preparing a synthetic 24 MP layer for GenGate took
  2.65 s; the UI answered during capture in 30 ms. This measures capture and
  preview preparation only, without inference. Browser/settings screenshots were
  inspected; metadata fields keep their full width and Save disables after saving.

Real inference, tensor-level checkpoint/LoRA compatibility, output quality,
VRAM peaks and speed remain intentionally untested. The shared GPU Python and
NN Switch installation were not modified. No push or public release.

Final optimized release, 29 focused native UI tests, all-target engine/UI clippy
with warnings denied, dependency layers, WASM and adversarial command panic hunt
passed. Menu parity was regenerated at 633/633 using the final release UI
library's native `parity::compute` / `to_markdown` functions; the earlier Cargo
generator builds were interrupted before completion.

Installed through the existing separate add-on's verified delta path. Editor
SHA-256: `cd4772370f77f4ef25f42910c7d4bf6c0a85cf65ab02150c23502cc7a9d1b61f`.
The previous installation and full editor profile were backed up. Preferences,
appearance and model sizes/timestamps were unchanged; the launcher recognizes
the new patch. The installed executable and installed Python host passed the
same synthetic MCP workflow (24 MP layer capture: 2.33 s, UI response: 42 ms).
The installed FIBO readiness check also passed without importing Torch.

Evidence: `.runtime/fibo-lora-gates.json`, `.runtime/fibo-lora-parity.log`,
`.runtime/fibo-lora-package.json`, `.runtime/fibo-lora-installed.json`,
`.runtime/lora-smoke-latest.json`, `.runtime/fibo-installed-readiness.json`
and `.runtime/fibo2-download.json`.

## 2026-10-23 - LoRA window and drag polish

The working FIBO/LoRA implementation was committed as `9021127` before these UI
changes; no push. LoRAs and LoRA settings now share GenGate's compact title-strip
renderer, left-aligned headings and vector close icon. LoRAs keeps collapse and
both windows use absolute pointer offsets for title dragging. The main GenGate
window uses the same close icon while retaining its mixed-weight model caption.

The table uses the Preferences checkbox widget, visible column boundaries and
left-aligned clipped text. A stable whole-cell interaction replaces the label's
drag target, so long, unrenamed filenames work independently of aliases. A themed
name badge follows the pointer and the prompt highlights as a drop target.

Thirty Studio UI tests and eight GenGate title/gesture tests passed, including a
real pointer drag from a truncated filename with no alias into the Studio prompt,
trigger insertion and preview state. All-target UI clippy with warnings denied
passed. Model inference remains deliberately excluded.

The final optimized build, dependency layers and WASM checks passed. Official MCP
verified matching title-strip heights, all close controls, table editing and the
unchanged generation/layer-restore transport with synthetic pixels. Screenshots
were inspected. A live width check caught growth caused by a gear button wider
than its column; the column now reserves the button's width and four successive
measurements remain stable. Only saved trigger words are inserted, as confirmed
by the user; an empty trigger string does not insert a filename.

Final candidate SHA-256:
`cb7c261c933be972294e3de338272874a03dd1e353eb2a5b2d5d3fba8d39d2d4`.
Installed after the user saved and closed PhotoCraft. The editor and profile were
backed up to `D:/Programs/GenGate/backups/lora-polish-1792780895106152600`.
Preferences and appearance were preserved; Python, engines and shared models
were unchanged. The installed executable and installed runtime passed the same
synthetic MCP workflow (24 MP capture: 2.39 s, UI response: 22 ms), with no model
inference. Launcher patch verification passed.
Evidence: `.runtime/lora-polish-gates.json`, `.runtime/lora-polish-titles.json`,
`.runtime/lora-polish-smoke.json`, `.runtime/lora-polish-package.json`,
`.runtime/lora-polish-installed.json` and `.runtime/lora-polish-installed-smoke.json`.


## 2026-10-24 - PhotoCraft 0.15.1 / GenGate 0.9.2

Ported to the official PhotoCraft 0.15.1 source at
`60c87b9884fdae0e464614d482a3bc435cbbc578`. Registered the SHA-256-verified
Windows x64 portable archive and both original executables in `editor-bases.json`.
The native build defaults and separate add-on packager now target this release;
the pinned release fonts and their notices are retained.

Setup now preserves FIBO selection and economy mode as well as per-preset
components/Constant LoRA strengths and segmentation preferences. A real BSDIFF
regression covers a host-version upgrade and restoring the new originals instead
of downgrading the editor. Python: 138 tests, five tensor skips. All-target native
clippy for engine, UI, desktop and CLI passed with warnings denied. The optimized
production editor and CLI built successfully.

Seven synthetic official-MCP scenarios passed: Studio LoRAs/FIBO and layer recipes,
selection fill, remove/fill feedback and queues, segmentation, independent
selection/generation workers, and full Qwen/FLUX workspaces. Updated the isolation
fixture for the LoRA keyword added to the pipeline; no production inference
change was needed. Inspected the LoRA/header screenshot. A 24 MP capture took
2.71 s; UI response was 42 ms. A synthetic project saved in PhotoCraft 0.12.0
opened, saved and reopened in 0.15.1 with identical prompt/LoRA metadata.

The production library's exact `parity::compute` and `to_markdown` functions
verified 633/633 live menu items and regenerated the native checklist. The separate
0.9.2 ZIP contains no complete editor or model weights. Its extracted installer
passed install, update, official-editor refresh/reapply, uninstall/restore and
reinstall on 0.15.1, including non-ASCII paths and preserving native preferences.

Full native suites passed: 2129 engine tests and 3712 UI tests, with 30 ignored.
The adversarial command panic hunt also passed with the HEIF decoder enabled
through `photocraft-io/heif`. The eight GenGate title/gesture tests are included in that full UI suite. A
focused Windows native-adapter/input-language regression also passed. Dependency
layers passed for 31 crates; WASM passed for 24 crates and the optional HEIF
configuration (native-only unused-code warnings remain). The parity report uses
the exact production-library functions above; a redundant debug-editor rebuild
for the default parity command was stopped after this equivalent check passed.

Installed the official update and separate GenGate add-on onto the existing
`D:/Programs/PhotoCraft` and `D:/Programs/GenGate`. Recovery backup:
`D:/Programs/GenGate/backups/photocraft015-1792867610165697200`.
All validated GenGate settings were preserved except the new runtime location;
unrelated native preferences, appearance and shared Models file sizes/timestamps
were unchanged. The launcher recognizes the new patch. The old owned Direct
worker was stopped; no model was started or downloaded and the GPU Python was
unchanged. Installed editor SHA-256:
`b1ffe89202b81c95d420725fdf0698201ea871e48fcdc97164f2c95ed2070e6c`.

The installed executable/CLI and installed runtime passed the same synthetic MCP
LoRA/FIBO/layer-restore workflow: 24 MP capture 2.53 s, UI response 45 ms.
The locally installed candidate ZIP was `GenGate-0.9.2-windows-x64-addon.zip` (299,591,908 bytes), SHA-256
`1fbde03d965bf345b262d12f97f2d7e8ead700e6838c6c6fcffb831655acc0e2`.
These checks validate the native editor patches retained in the `v0.9.2` release.
Evidence: `.runtime/photocraft015-gates.json`, `.runtime/photocraft015-candidate.json`,
`.runtime/photocraft015-installer-smoke.json`, `.runtime/photocraft015-lora-smoke.json`,
`.runtime/photocraft015-previous-document.json`, `.runtime/photocraft015-parity-direct.json`
`.runtime/photocraft015-python-final.log`, `.runtime/photocraft015-installed.json`
and `.runtime/photocraft015-installed-mcp.json`.

### 0.9.2 publication checks

The first GitHub CI run exposed the Windows shortcut target setter using the
system ANSI code page and a test comparing a short temporary path against its
resolved spelling. Shortcut creation and repair now use `IShellLinkW` and
`IPersistFile`; the regression covers mixed Cyrillic/Chinese paths, including
consolidation, repeated setup and restoring the plain editor shortcuts. The same
regression passed using the packaged embedded Python and packaged scripts. The
FIBO test compares resolved paths. Native editor binaries and model code are
unchanged.

The final release ZIP contains 296504547 bytes; all manifest hashes and
ZIP CRC checks pass. SHA-256:
`cd9c00dcb9bec2d3afa353b53696747dc3c7fba5c9faf486e9b79de027693546`.

## 2026-10-26: PhotoCraft 0.16.0 compatibility

Pinned the official `v0.16.0` source at
`b1794c6e0608ccfc887213dcf58398977c5cb75e`. The official Windows x64
archive SHA-256 is
`3e634f7e3cc95476c369d59ef0cfed3d1dd6fafd3c351ad81a4ddf3bd792e99d`;
both executable hashes are registered in `editor-bases.json`. The official
release retains the same pinned craft-fonts revision.

The new last-adjustment-settings shortcut flag is preserved while carrying the
autorepeat flag through dispatch. Three synthetic preparer regressions cover
current/earlier dispatch, idempotence and rejecting changed integration points.
The larger control snapshot needs a macro expansion limit of 256; this changes
no runtime input bounds or protocol fields. Python: 141 tests, five tensor skips.
Native and installer results for the complete development build are recorded
below. No checkpoint inference is part of these checks.

## 0.9.3 development: Studio ComfyUI workflows — 2026-10-26

- **155 Python tests: 147 passed, eight skipped** in the lightweight host. The three new pixel/tensor cases also passed in the existing ComfyUI Python with NumPy-backed test tensors, without importing torch; five existing model-tensor tests remain skipped in the host.
- Native validation passed **2,221 engine and 3,841 UI tests**, with 14 and 18 ignored respectively. The final UI run was interrupted by the turn limit; its remaining unreported cases passed on 2026-10-27 using the same compiled test executable. This includes the new retouch-queue regression. No upstream translation tests were excluded.
- Final optimized release build and all-target clippy with warnings denied passed. Dependency layering passed for 31 crates; WASM passed for 24 crates and HEIF codecs. The adversarial-command panic hunt and Windows input-layout regression passed. Exact production `parity::compute`/`to_markdown`, the functions used by the upstream parity example, produced **633/633** live menu entries and regenerated the native checklist.
- Actual ComfyUI ran on a dedicated CPU-only server with isolated input, output, temporary, user and database folders. IN → ImageInvert → OUT returned exact expected pixels and dimensions; alpha-mask polarity, fresh data on repeated graphs, empty-prompt/text-only graphs, batches and multiple OUT nodes passed. Only core image operations ran: no checkpoints, diffusion models or CUDA initialization. Workflow execution succeeds without editing-preset components; quick editing still validates its own preset.
- Official PhotoCraft MCP checked the final workflow UI with synthetic server results: empty-prompt/no-document generation, variable output sizes and counts, layer masks/names, prompt/seed/LoRA/workflow metadata, native save/reopen, layer restoration and lazy document/layer/selection capture. The same workflow check passed against the installed editor and bundled runtime. The Studio screenshot was inspected in the Studio theme.
- Existing LoRA, selection fill, queue/progress, segmentation, process isolation and Qwen/FLUX workspace checks passed with synthetic workers. The 0.16 retouch dispatcher now enters the shared queue before launching a native Remove job, including individual strokes; its native paint-target field is retained. The preparer handles both old and new dispatch shapes idempotently and rejects unknown integration points.
- The ZIP's CRC and **2,511 manifest files** passed verification. Its embedded Python installed onto an isolated official 0.16 editor in a Unicode path; repeat install, editor refresh/reapply, uninstall/original restore and reinstall passed. The archive contains binary deltas, its host and bridge nodes, **no complete PhotoCraft editor or model weights**. The lightweight host contains no torch.
- Updated the local official editor to **PhotoCraft 0.16.0** and its separate add-on to **GenGate 0.9.3**, with a prior program/profile backup. Native preferences and layout hashes are preserved, all **329 shared model files** retain their sizes/timestamps, and the user's **Direct / Qwen** choice remains selected. The installer refreshed the canonical PhotoCraft shortcuts without starting an engine.

Development archive used for installer validation, before the release README refresh: `GenGate-0.9.3-windows-x64-addon.zip`, **343,472,789 bytes**, SHA-256 `e4708f1c07d2fb565dfa607f051ad37b43a7810d4de3cd6a8b60a4e285609a08`.

Installed editor SHA-256: `c5624037ab749363d97822aa1e62d953d9e812a709319318652aa7e1d7900c43`.
Installed CLI SHA-256: `e6096b2eaea495cfe530b8a27af8466a275ed1112b6bd31259efde60a8de96af`.

Evidence: `.runtime/workflow-native-gates.json`, `.runtime/workflow-final-ui-gates.json`, `.runtime/workflow-compat-mcp.json`, `.runtime/comfy-workflow-cpu-latest.json`, `.runtime/workflow-mcp-latest.json`, `.runtime/workflow-delivery.json`, `.runtime/addon-validation.json`, `.runtime/workflow-parity.json` and `.runtime/workflow-installed.json`. Real model quality, GPU memory use and custom third-party workflow dependencies were not tested. No push, tag or release publication is part of this update.

## 0.9.3 release packaging — 2026-10-27

The release README and download links now point to v0.9.3. Only the bundled README and its manifest entry changed; every runtime file and editor delta is byte-identical to the installed, validated development package. The refreshed ZIP passed CRC and all **2,511 file hashes**. It contains no complete PhotoCraft editor or model weights. No additional inference or software installation was performed for publication.

Release archive: `GenGate-0.9.3-windows-x64-addon.zip`, **343,472,767 bytes**, SHA-256 `4036b795e5a7b94969f13ff9f56d9b83f8bcb06c83649e0b4db54d17aa176aac`. Evidence: `.runtime/release093-package.json`.
