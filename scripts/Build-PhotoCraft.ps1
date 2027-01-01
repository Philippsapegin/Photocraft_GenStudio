param([switch]$SkipClone, [switch]$SkipBuild, [string]$Python = '',
      [ValidateSet('0.17.0','0.18.0','0.19.0','0.20.1','0.20.2','0.21.0','0.22.0','0.23.1','0.24.4','0.24.6','0.25.0')][string]$HostVersion = '0.25.0', [string]$TargetDir = '')
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path $PSScriptRoot -Parent
$sourceName = if ($HostVersion -eq '0.8.2') { 'photocraft-source' } else { 'photocraft-' + $HostVersion }
$source = Join-Path $projectRoot ('.runtime\' + $sourceName)
$bases = Get-Content -LiteralPath (Join-Path $projectRoot 'photocraft\editor-bases.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$expected = $bases.$HostVersion.upstream
if (-not $Python) {
    $Python = Join-Path $projectRoot '.venv\Scripts\python.exe'
    if (-not (Test-Path -LiteralPath $Python)) { $Python = (Get-Command python -ErrorAction Stop).Source }
}
if (-not (Test-Path -LiteralPath (Join-Path $source 'Cargo.toml'))) {
    if ($SkipClone) { throw 'PhotoCraft source is missing.' }
    git clone --depth 1 --branch ('v' + $HostVersion) https://github.com/storytold/photocraft.git $source
    if ($LASTEXITCODE) { throw 'PhotoCraft source download failed.' }
}
$revision = git -C $source rev-parse HEAD
if ($revision -ne $expected) { throw ('Expected PhotoCraft ' + $HostVersion + ' at the pinned commit.') }
& $Python (Join-Path $PSScriptRoot 'prepare_photocraft.py') $source
if ($LASTEXITCODE) { throw 'Could not apply Gen Studio integration.' }
if(Test-Path -LiteralPath (Join-Path $source 'craft-i18n.rev')){
    $env:CRAFT_I18N_DIR=Join-Path $source '.gengate-build\craft-i18n'
    $env:CRAFT_I18N_REQUIRED='1'
}
if (-not $SkipBuild) {
    if ($HostVersion -ne '0.8.2') {
        $fontRootJson = & $Python -X utf8 (Join-Path $PSScriptRoot 'prepare_craft_fonts.py') --host-version $HostVersion --json
        if ($LASTEXITCODE) { throw 'Could not verify the official PhotoCraft release fonts.' }
        $fontRoot = $fontRootJson | ConvertFrom-Json
        $env:CRAFT_FONTS_DIR = [string]$fontRoot
        $env:CRAFT_FONTS_REQUIRED = '1'
    }
    $formatPackages = @('-p','photocraft-engine','-p','photocraft-ui-egui','-p','photocraft','-p','photocraft-cli')
    if (Test-Path -LiteralPath (Join-Path $source 'crates/engine-core/Cargo.toml')) { $formatPackages += @('-p','photocraft-engine-core','-p','photocraft-engine-paint') }
    Push-Location $source
    try {
        # Formatting the whole growing workspace can exceed Windows' command-line
        # limit. These are the only crates modified by the integration.
        cargo fmt @formatPackages
        if ($LASTEXITCODE) { throw 'Could not format the integration.' }
        # Resolve hooks anchored in the newly formatted generated sections. A
        # fresh upstream checkout and an already prepared checkout must converge.
        & $Python (Join-Path $PSScriptRoot 'prepare_photocraft.py') $source
        if ($LASTEXITCODE) { throw 'Could not finish the native integration.' }
        cargo fmt @formatPackages
        if ($LASTEXITCODE) { throw 'Could not format the completed integration.' }
        # Keep peak compiler memory bounded on the same machine that runs the image editor.
        $env:CARGO_PROFILE_RELEASE_LTO = 'false'
        $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '8'
        if ($TargetDir) { $env:CARGO_TARGET_DIR = $TargetDir }
        # Preparing the pinned source adds local framework and connector crates to the graph.
        cargo metadata --format-version 1 | Out-Null
        if ($LASTEXITCODE) { throw 'Could not resolve the prepared PhotoCraft dependency graph.' }
        cargo build --release --locked -p photocraft -p photocraft-cli --features heif -j 2
        if ($LASTEXITCODE) { throw 'PhotoCraft build failed.' }
    } finally { Pop-Location }
}
$outputTarget = if ($TargetDir) { $TargetDir } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $source 'target' }
Write-Host (Join-Path $outputTarget 'release\photocraft.exe')
