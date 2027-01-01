# Development

The public beta is Windows x64. The source repository contains the Python host and native integration templates, not a second copy of PhotoCraft or model weights.

Current readiness findings and release acceptance criteria: [0.10.0 audit](AUDIT_0.10.0.md).

Completed real inference runs and user acceptance: [model validation](MODEL_VALIDATION.md).
The standard automated checks below remain synthetic and do not load checkpoints.

## Updating PhotoCraft

Follow the ordered workflow in [AGENTS.md](../AGENTS.md): install the official stable editor in isolation, attempt GenGate deployment, then inspect upstream release notes and validate the affected scenarios. Fix failures before packaging or publishing. Keep the user's working installation and profile intact until the candidate passes.

## Host tests

Python 3.10+:

```powershell
python -m venv .venv
.venv\Scripts\python.exe -m pip install -r requirements.txt
.venv\Scripts\python.exe -m unittest discover -s tests -v
```

Tests use synthetic images and mock model components. Tensor-level tests skip when torch is unavailable. With a CUDA Python that already has torch installed, they can also be run on CPU without loading any weights:

```powershell
$env:CUDA_VISIBLE_DEVICES = ''
# Replace the path with your GPU Python. No real generation is submitted.
& '<GPU-Python>\python.exe' -c "import os,sys; sys.path.insert(0,os.getcwd()); import unittest; suite=unittest.defaultTestLoader.discover('tests',pattern='test_direct_inpaint.py'); result=unittest.TextTestRunner(verbosity=2).run(suite); sys.exit(not result.wasSuccessful())"
```

## Build the native editor

Install Git, Rust **1.100.0** (the pinned upstream toolchain), MSVC Build Tools with the Windows SDK, and PhotoCraft's native build prerequisites from its [pinned development guide](https://github.com/storytold/photocraft/blob/ce1b4ec6683c161b9686fd20ccd735539a729eaa/docs/development.md). Then:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/Build-PhotoCraft.ps1
```

This builds pinned PhotoCraft v0.25.0 at `ce1b4ec6683c161b9686fd20ccd735539a729eaa` in `.runtime/photocraft-0.25.0`, applies the templates and hooks, formats Rust and builds both executables with HEIF support. Pass `-HostVersion 0.24.6` for the preceding source base; `-TargetDir` can reuse an existing Cargo cache. The preparer rejects changed integration points rather than silently patching another upstream version. The build script completes two prepare/format passes on fresh sources; subsequent passes retain the same generated source. Upstream remains under MIT OR Apache-2.0. PhotoCraft 0.24 splits engine state and paint commands into separate crates; run targeted checks on `photocraft-engine-core` and `photocraft-engine-paint` as well as the UI. Read its `AGENTS.md` and contribution instructions before editing upstream code.

For 0.17.0, 0.18.0, 0.19.0, 0.20.1, 0.20.2, 0.21.0, 0.22.0 and 0.23.1 the script also obtains the official release's `craft-fonts` revision `b076417b5880bd4154bd22f00695b1d28c6bea83`, verifies all 13 font hashes and sets `CRAFT_FONTS_DIR` with `CRAFT_FONTS_REQUIRED=1`. Font files stay in the ignored build cache; the add-on retains their OFL copyright/license notices.

For 0.25.0, the official fonts pin is `cc9269cd8d8258785dac603fba3122e5d2556795` (21 verified fonts). Current native preferences live in `config.toml`; installer updates touch only the GenGate section and retain comments and other editor settings.

The locally reconstructed patched binaries contain neutral compiled defaults. On startup they read `runtime/config.photocraft.json` next to the existing PhotoCraft executable; saved PhotoCraft preferences then take precedence. Setup points these settings at the separately installed GenGate runtime. No developer paths or personal settings belong in a release.

After editing native templates, run preparation before formatting/building. Copying a template directly into the generated source bypasses compatibility transforms for current PhotoCraft widgets, IDs and split tool settings. Keep build/test output in logs and inspect errors and final status. For a layout-only follow-up, rerun the affected UI checks instead of repeating the host compatibility audit.

PhotoCraft 0.25.0 embeds its interface catalogs from the separate `craft-i18n` repository. Preparation reads `craft-i18n.rev`, verifies a clean checkout of that exact revision and copies its catalogs and proofing data into `.gengate-build/craft-i18n`. GenGate additions are written only into that private overlay. The generated Cargo environment requires these catalogs for builds, tests and checks; the source cache stays unchanged. The package retains the catalog licenses and source revision.

Targeted native checks after changing the templates:

```powershell
$env:GENSTUDIO_NO_PROCESS = '1'
cargo test --manifest-path .runtime/photocraft-0.25.0/Cargo.toml -p photocraft-engine --lib genstudio::
cargo clippy --manifest-path .runtime/photocraft-0.25.0/Cargo.toml -p photocraft-engine --all-targets -- -D warnings
```

Follow upstream's broader checks when changing commands, document structures or UI. Native validation uses engine/UI tests and synthetic official-MCP checks. The older 0.12.0 suite had two unrelated localization assertion failures; current results and any limitations are recorded in [VALIDATION.md](VALIDATION.md).

The `photocraft_*_smoke.py` scripts launch an isolated editor/profile and synthetic HTTP backend. Pass `--exe` when the executable is outside the default build folder; `PHOTOCRAFT_CLI` can select a matching CLI executable. Do not use their explicit real-backend start flags unless you intend to start that service. No release validation requires real inference.

### Windows layout-switch regression

PhotoCraft 0.12.0 automatically initialized wgpu's WGL backend even when rendering
through a native backend. Its hidden WGL window lives on a thread that waits on a
channel without pumping Windows messages. A `WM_INPUTLANGCHANGEREQUEST`, including
the one sent by NN Switch after text correction, can then block the main window
while Windows notifies that hidden window. PhotoCraft 0.25.0 now handles this in its own Windows startup code. The preparer for older builds excludes unused GL
initialization from Automatic when DX12 adapters exist. Intel retains its native
DX12 protection; explicit backend overrides and GL-only fallback remain available.

To exercise both actual NN Switch modes, keep NN Switch running with its saved
English/Russian bindings and run on Windows:

```powershell
.venv\Scripts\python.exe scripts/photocraft_layout_smoke.py --exe '<PhotoCraft>/photocraft.exe' --cli '<PhotoCraft>/photocraft-cli.exe'
```

This uses a disposable profile, a white test document, real keyboard input and the
official MCP bridge. It checks both conversion directions, repeated Backspace with
the pointer outside the prompt, unchanged document data and continued response.
Engine startup and inference are disabled. It briefly takes focus; do not type in
another application during the check. Reports/screenshots stay in `.runtime`.

## Package the Windows ZIP

```powershell
python scripts/build_editor_patch.py --original .runtime/release0105/official --modified .runtime/photocraft-0.25.0/target/release --output .runtime/patches-0.10.5 --host-version 0.25.0 --upstream ce1b4ec6683c161b9686fd20ccd735539a729eaa
python scripts/package_windows.py --patches .runtime/patches-0.10.5 --output-dir dist/0.10.5
```

Obtain the official Windows portable archive recorded in `photocraft/editor-bases.json`, verify its archive hash and extract the original editor/CLI into `.runtime/official/<version>`. Select the actual Cargo output directory with `--modified`. Use a fresh patch output directory for each release to avoid bundling unrelated older patches. The patch builder checks both input file hashes against that record, builds deltas and verifies exact forward reconstruction; existing entries for other supported bases are retained. New upstream versions require porting and validating the native integration, recording new official hashes and building another catalog entry; relabeling an old patch is not compatibility.

The packager obtains the pinned Comfy model library and LanPaint **code**, and the SHA-256-pinned embedded CPython / host wheels from `packaging/runtime-lock.json`. It never obtains model weights. Use `--core` and `--lanpaint` to reuse existing pinned source checkouts; `--upstream` selects the licensed source build. The result is in the selected `--output-dir`, along with `SHA256SUMS.txt`. Use a fresh directory for each release to preserve historical assets.

The archive contains binary deltas and their catalog, local host, Python runtime, original source for the separate GPL libraries, notices, a manifest with per-file SHA-256 values, graphical setup and an uninstall entry point. Complete PhotoCraft editor/CLI files are forbidden by package verification. Host wheel distributions, including the BSD-licensed `bsdiff4` decoder, keep their license files.

The packager refuses to overwrite a staging directory, archive or checksum file. Select a fresh `--output-dir` before rebuilding. Compare the manifest and run setup with a temporary destination and `--no-shortcuts` for automated verification. Do not include `config.local.json`, `config.photocraft.json`, user profiles, document screenshots, logs, model files or an entire developer `.runtime` directory in Git.

## Release

The floating Studio uses the existing native viewport mechanism and a local
overlay of the pinned eframe source. See [FLOATING_PALETTE.md](FLOATING_PALETTE.md)
for preparation, ownership, geometry and isolated MCP checks. Add `--interactive`
to `scripts/photocraft_palette_smoke.py` for human review with a private profile
and synthetic generation.

### Installer preview

Double-click `scripts/Preview-Setup.cmd` to inspect the current setup window.
It works from the source checkout with GenGate already installed and does not
require the packaged Python runtime. Fields, engine choices and Browse remain
interactive; Install and Open PhotoCraft perform no action in preview mode.
Closing the preview discards edits. The window uses the production layout and
styling. This launcher is a development tool and is not included in releases.

To inspect a completion state:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -STA -File packaging/Setup.ps1 -Preview -ValidationState warning
```

Use `ready`, `success`, `warning` or `failed`. Add `-ValidateOnly -SelfTest
-ValidationScreenshot <absolute PNG path>` for an offscreen preview check that
also verifies that both action-button states remain inert.

The Windows setup window can be checked without installing or loading models:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -MTA -File scripts/setup_window_smoke.ps1
```

This opens and cancels the native folder dialog through its own COM event callback,
checks child exit codes and path quoting, and renders ready/success/warning/failure
states offscreen. Pass `-Bundle <extracted ZIP folder>` to check the distributed
bootstrap and UI. Screenshots and the report stay in `.runtime`.

1. Finish host, native and installer checks; test the extracted archive with an isolated profile. Keep actual inference opt-in.
2. Update the version in `packaging/installer.py`, `genstudio/__init__.py`, `packaging/SetupWindow.ps1`, README download links and release notes together.
3. Commit the source. Create a matching version tag and upload the Windows ZIP and `SHA256SUMS.txt` as GitHub Release assets. Never commit binaries or weights to Git.
4. Verify the public release metadata and asset names. Write concise user-facing release notes following [AGENTS.md](../AGENTS.md). Keep engineering details, validation evidence and unresolved investigations in development/audit documents.

GitHub Actions runs Python tests for source changes. Release packaging is currently performed on Windows with the documented pinned build; the repository does not claim a fully automated or signed release pipeline.

## Workflow bridge checks

`tests/test_comfy_workflow.py` checks the graph/file/provenance contract. Its three pixel tests use NumPy from an existing ComfyUI Python; the lightweight host skips those tests without adding NumPy to its runtime. They use synthetic tensors and PNGs, without importing torch.

```powershell
.venv\Scripts\python.exe scripts/comfy_workflow_smoke.py --comfy '<ComfyUI>' --python '<ComfyUI Python>\python.exe'
.venv\Scripts\python.exe scripts/photocraft_workflow_smoke.py --exe '<patched PhotoCraft>\photocraft.exe' --cli '<patched PhotoCraft>\photocraft-cli.exe'
```

The first is explicitly CPU-only, installs the managed bridge and runs core ImageInvert/EmptyImage nodes on a dedicated server with isolated I/O/user folders. The second uses official PhotoCraft MCP and a synthetic host, including variable output sizes/batches, masks, recipe restore and main selection references. Both exclude checkpoint inference. See [COMFY_WORKFLOWS.md](COMFY_WORKFLOWS.md) for the user-facing protocol and limits.
