param(
    [Parameter(Mandatory = $true)]
    [string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$bundle = [IO.Path]::GetFullPath($OutputDirectory)
$target = 'x86_64-pc-windows-msvc'

function Invoke-Tool([string]$Executable, [string[]]$Arguments) {
    & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Executable failed with exit code $LASTEXITCODE"
    }
}

Push-Location $root
$previousFlags = $env:RUSTFLAGS
try {
    if (Test-Path -LiteralPath $bundle) {
        throw "Package destination must be new: $bundle"
    }
    $toolchain = Join-Path $bundle 'toolchain'
    $examples = Join-Path $bundle 'examples'
    $interop = Join-Path $examples 'interop'
    $licenses = Join-Path $bundle 'licenses'
    New-Item -ItemType Directory -Path $toolchain, $interop, $licenses | Out-Null

    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    Invoke-Tool cargo @('build', '--locked', '--release', '--target', $target)
    Copy-Item "target/$target/release/niron.exe" $bundle

    $sysroot = (rustc --print sysroot).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Could not find the Rust sysroot' }
    Copy-Item "$sysroot/lib/rustlib/$target/bin/rust-lld.exe" $toolchain
    Copy-Item "$sysroot/share/doc/rust/licenses" (Join-Path $licenses 'rust') -Recurse

    Invoke-Tool zig @('cc', '-target', 'x86_64-windows-gnu', '-O2', '-fno-stack-protector',
        '-D__USE_MINGW_ANSI_STDIO=0', '-DNIRON_PORTABLE_WINDOWS', '-c',
        'runtime/console.c', '-o', (Join-Path $toolchain 'console.obj'))
    foreach ($library in @('kernel32', 'ucrtbase')) {
        Invoke-Tool zig @('dlltool', '-m', 'i386:x86-64', '-d', "runtime/$library.def",
            '-l', (Join-Path $toolchain "$library.lib"))
    }

    Invoke-Tool rustc @('--edition=2024', '--target', $target, '--crate-type', 'cdylib',
        '-C', 'target-feature=+crt-static', '-C', 'panic=abort', '-O',
        'examples/interop/bridge.rs', '-o', (Join-Path $interop 'niron_demo_bridge.dll'))
    Invoke-Tool zig @('dlltool', '-m', 'i386:x86-64', '-d', 'examples/interop/bridge.def',
        '-l', (Join-Path $interop 'niron_demo_bridge.lib'))
    Copy-Item examples/interop/*.nrn, examples/interop/Bridge.java $interop
    Copy-Item examples/*.niron, examples/*.nrn $examples
    Copy-Item scripts/Niron-Check.cmd, scripts/Niron-Associate.cmd, README.md, README.ru.md $bundle
    Copy-Item docs (Join-Path $bundle 'docs') -Recurse
    Copy-Item LICENSE, LICENSE.ru.md, LICENSING.md, COPYRIGHT, NOTICE, AUTHORS.md, THIRD-PARTY.md, TRADEMARKS.md, COMMERCIAL-LICENSING.md, CLA.md, GOVERNANCE.md, CONTRIBUTING.md, CONTRIBUTING.ru.md, SECURITY.md, PRIVACY.md, CITATION.cff $bundle
    # Windows is case-insensitive: LICENSES in source and licenses in the ZIP share a directory name.
    Copy-Item LICENSES/*.txt $licenses
    Copy-Item examples/LICENSE $examples
    $runtimeSources = New-Item -ItemType Directory -Path (Join-Path $bundle 'runtime')
    Copy-Item runtime/LICENSE, runtime/*.c, runtime/*.def $runtimeSources.FullName
    Copy-Item docs/LICENSE (Join-Path $bundle 'docs/LICENSE') -Force
    Copy-Item scripts/START-HERE.txt $bundle
    Copy-Item examples/interop/bridge.rs, examples/interop/bridge.py, examples/interop/bridge.def $interop

    $metadata = cargo metadata --locked --format-version 1 --filter-platform $target
    if ($LASTEXITCODE -ne 0) { throw 'Could not list compiler dependencies' }
    foreach ($package in ($metadata | ConvertFrom-Json).packages) {
        if (-not $package.source) { continue }
        $source = Split-Path -Parent $package.manifest_path
        $destination = New-Item -ItemType Directory -Path (Join-Path $licenses "$($package.name)-$($package.version)")
        "$($package.name) $($package.version): $($package.license)" |
            Set-Content -LiteralPath (Join-Path $destination.FullName 'license-expression.txt') -Encoding UTF8
        Get-ChildItem -LiteralPath $source -File |
            Where-Object { $_.Name -match '^(LICENSE|COPYING|NOTICE)' } |
            Copy-Item -Destination $destination.FullName
    }
} finally {
    $env:RUSTFLAGS = $previousFlags
    Pop-Location
}
