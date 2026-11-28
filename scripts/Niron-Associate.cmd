@echo off
setlocal
set "NIRON_ASSOC_SELF=%~f0"
set "NIRON_ASSOC_MODE=%~1"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command "$text = [IO.File]::ReadAllText($env:NIRON_ASSOC_SELF); $marker = [string][char]10 + '# NIRON_POWERSHELL'; $start = $text.IndexOf($marker, [StringComparison]::Ordinal); if ($start -lt 0) { exit 2 }; Invoke-Expression ($text.Substring($start + 1))"
set "NIRON_ASSOC_STATUS=%ERRORLEVEL%"
if /i not "%~1"=="--ci" if /i not "%~2"=="--ci" pause
exit /b %NIRON_ASSOC_STATUS%
# NIRON_POWERSHELL
$ErrorActionPreference = 'Stop'
$root = Split-Path -LiteralPath $env:NIRON_ASSOC_SELF
$compiler = Join-Path $root 'niron.exe'
$mode = $env:NIRON_ASSOC_MODE
$progId = 'Niron.Source.1'
$extensions = @('.niron', '.nrn')
$classes = $null
try {
    if ($mode -and $mode -notin @('--ci', '--remove')) {
        throw 'Usage: Niron-Associate.cmd [--remove]'
    }
    if ($mode -ne '--remove' -and -not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
        throw "Compiler missing: $compiler. Download Niron-Windows-x64.zip from https://github.com/LuwnFM/Niron/releases (Assets, NOT Source code), extract the whole archive and run this script from its root."
    }
    $classes = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Software\Classes')
    if ($mode -eq '--remove') {
        foreach ($extension in $extensions) {
            $key = $classes.OpenSubKey($extension, $true)
            if ($null -eq $key) { continue }
            try {
                if ($key.GetValue('') -eq $progId) { $key.DeleteValue('', $false) }
                $openWith = $key.OpenSubKey('OpenWithProgids', $true)
                if ($null -ne $openWith) {
                    try { $openWith.DeleteValue($progId, $false) } finally { $openWith.Dispose() }
                }
            } finally { $key.Dispose() }
        }
        $classes.DeleteSubKeyTree($progId, $false)
        Write-Host 'Niron registration removed. Windows may retain your chosen default app.'
    } else {
        $key = $classes.CreateSubKey($progId)
        try {
            $key.SetValue('', 'Niron source file')
            $icon = $key.CreateSubKey('DefaultIcon')
            try {
                $icon.SetValue('', ('"{0}",0' -f $compiler))
            } finally { $icon.Dispose() }
            $command = $key.CreateSubKey('shell\open\command')
            try {
                $command.SetValue('', ('"{0}" launch -- "%1"' -f $compiler))
            } finally { $command.Dispose() }
        } finally { $key.Dispose() }
        foreach ($extension in $extensions) {
            $existing = [Microsoft.Win32.Registry]::ClassesRoot.OpenSubKey($extension)
            $current = $null
            if ($null -ne $existing) {
                try { $current = $existing.GetValue('') } finally { $existing.Dispose() }
            }
            $key = $classes.CreateSubKey($extension)
            try {
                $openWith = $key.CreateSubKey('OpenWithProgids')
                try { $openWith.SetValue($progId, '') } finally { $openWith.Dispose() }
                if (-not $current -or $current -eq $progId) {
                    $key.SetValue('', $progId)
                    Write-Host "Registered $extension for Niron."
                } else {
                    Write-Host "Added Niron to Open with for $extension; existing default preserved."
                }
            } finally { $key.Dispose() }
        }
        Write-Host 'Double-click a trusted Niron source file to compile and run it.'
        Write-Host 'If Windows keeps another default, use Open with and choose niron.exe.'
        Write-Host 'Run this script again if the compiler folder moves.'
    }
    try {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class NironShell {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(uint eventId, uint flags, IntPtr item1, IntPtr item2);
}
'@
        [NironShell]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    } catch {
        Write-Host 'Explorer refresh unavailable; sign out and back in if needed.'
    }
    exit 0
} catch {
    Write-Host "Niron association failed: $($_.Exception.Message)"
    exit 1
} finally {
    if ($null -ne $classes) { $classes.Dispose() }
}
