@echo off
setlocal
set "NIRON_CHECK_SELF=%~f0"
set "NIRON_CHECK_CI=%~1"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -Command "$text = [IO.File]::ReadAllText($env:NIRON_CHECK_SELF); $marker = [string][char]10 + '# NIRON_POWERSHELL'; $start = $text.IndexOf($marker, [StringComparison]::Ordinal); if ($start -lt 0) { exit 2 }; Invoke-Expression ($text.Substring($start + 1))"
set "NIRON_CHECK_STATUS=%ERRORLEVEL%"
if /i not "%~1"=="--ci" pause
exit /b %NIRON_CHECK_STATUS%
# NIRON_POWERSHELL
$ErrorActionPreference = 'Stop'
$root = Split-Path -LiteralPath $env:NIRON_CHECK_SELF
$compiler = Join-Path $root 'niron.exe'
$examples = Join-Path $root 'examples'
$interop = Join-Path $examples 'interop'
$timestamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
$report = Join-Path ([IO.Path]::GetTempPath()) "Niron-Check-$timestamp-$PID"
$utf8 = New-Object Text.UTF8Encoding($false)
$log = Join-Path $report 'summary.txt'
$script:failed = 0
$script:passed = 0
$script:skipped = 0
$script:step = 0
New-Item -ItemType Directory -Path $report | Out-Null

function Write-Log([string]$Message) {
    Write-Host $Message
    [IO.File]::AppendAllText($log, $Message + [Environment]::NewLine, $utf8)
}

function Quote-Argument([string]$Argument) {
    return '"' + (($Argument -replace '(\\*)"', '$1$1\"') -replace '(\\+)$', '$1$1') + '"'
}

function Invoke-Checked {
    param(
        [string]$Name,
        [string]$Executable,
        [string[]]$CommandArguments = @(),
        [int]$Exit = 0,
        [string]$Stdout,
        [string]$StderrContains
    )
    $script:step++
    $prefix = Join-Path $report ('{0:D2}-{1}' -f $script:step, $Name)
    $outFile = "$prefix.stdout.txt"
    $errFile = "$prefix.stderr.txt"
    $commandLine = ($CommandArguments | ForEach-Object { Quote-Argument $_ }) -join ' '
    [IO.File]::WriteAllText("$prefix.command.txt", "$Executable $commandLine", $utf8)
    try {
        $info = New-Object Diagnostics.ProcessStartInfo
        $info.FileName = $Executable
        $info.Arguments = $commandLine
        $info.WorkingDirectory = $report
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        $process = New-Object Diagnostics.Process
        $process.StartInfo = $info
        $stdoutStream = [IO.File]::Create($outFile)
        try {
            $stderrStream = [IO.File]::Create($errFile)
            try {
                if (-not $process.Start()) { throw 'Could not start the process' }
                $stdoutCopy = $process.StandardOutput.BaseStream.CopyToAsync($stdoutStream)
                $stderrCopy = $process.StandardError.BaseStream.CopyToAsync($stderrStream)
                if (-not $process.WaitForExit(60000)) {
                    $process.Kill()
                    $process.WaitForExit()
                    throw 'Timed out after 60 seconds'
                }
                if (-not [Threading.Tasks.Task]::WaitAll(
                        [Threading.Tasks.Task[]]@($stdoutCopy, $stderrCopy), 5000)) {
                    throw 'Timed out while collecting process output'
                }
                $result = $process.ExitCode
                [IO.File]::AppendAllText("$prefix.command.txt", "`r`nExit code: $result", $utf8)
            } finally {
                $stderrStream.Dispose()
            }
        } finally {
            $stdoutStream.Dispose()
            $process.Dispose()
        }
        if ($result -ne $Exit) { throw "exit $result, expected $Exit" }
        if ($PSBoundParameters.ContainsKey('Stdout')) {
            $actual = [IO.File]::ReadAllText($outFile, $utf8) -replace "`r`n", "`n"
            if ($actual -cne $Stdout) { throw 'unexpected standard output' }
        }
        if ($StderrContains -and -not [IO.File]::ReadAllText($errFile, $utf8).Contains($StderrContains)) {
            throw "standard error does not contain $StderrContains"
        }
        $script:passed++
        Write-Log "PASS $Name"
        return $outFile
    } catch {
        $script:failed++
        Write-Log "FAIL ${Name}: $($_.Exception.Message)"
    }
}

function Find-Interpreter([string]$Variable, [string]$Name) {
    $configured = [Environment]::GetEnvironmentVariable($Variable)
    if ($configured) {
        if (Test-Path -LiteralPath $configured -PathType Leaf) {
            return (Resolve-Path -LiteralPath $configured).Path
        }
        throw "$Variable points to a missing executable"
    }
    $candidate = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($candidate -and $candidate.Source -notlike '*\Microsoft\WindowsApps\*') {
        return $candidate.Source
    }
}

$names = @('PATH', 'LIB', 'LIBPATH', 'INCLUDE', 'NIRON_ZIG', 'CC', 'NIRON_PYTHON', 'NIRON_JAVA')
$original = @{}
foreach ($name in $names) { $original[$name] = [Environment]::GetEnvironmentVariable($name) }

try {
    $os = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    Write-Log "Windows: $($os.ProductName) $($os.DisplayVersion), build $($os.CurrentBuild).$($os.UBR)"
    Write-Log "OS 64-bit: $([Environment]::Is64BitOperatingSystem), process 64-bit: $([Environment]::Is64BitProcess)"
    Write-Log "PowerShell: $($PSVersionTable.PSVersion)"
    foreach ($name in @('niron.exe', 'toolchain/rust-lld.exe', 'toolchain/console.obj',
        'toolchain/kernel32.lib', 'toolchain/ucrtbase.lib', 'examples/interop/niron_demo_bridge.dll')) {
        $path = Join-Path $root $name
        if (Test-Path -LiteralPath $path -PathType Leaf) {
            $hashAlgorithm = [Security.Cryptography.SHA256]::Create()
            try {
                $fileStream = [IO.File]::OpenRead($path)
                try {
                    $hash = [BitConverter]::ToString($hashAlgorithm.ComputeHash($fileStream)).Replace('-', '')
                } finally {
                    $fileStream.Dispose()
                }
            } finally {
                $hashAlgorithm.Dispose()
            }
            Write-Log "$name SHA256 $hash"
        } else {
            throw "Package file is missing: $name. Expected under $root. Download Niron-Windows-x64.zip from https://github.com/LuwnFM/Niron/releases (Assets, NOT Source code) and extract the entire archive."
        }
    }

    $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
    foreach ($name in @('LIB', 'LIBPATH', 'INCLUDE')) {
        [Environment]::SetEnvironmentVariable($name, $null)
    }
    $env:NIRON_ZIG = Join-Path $report 'zig-must-not-be-called.exe'
    $env:CC = Join-Path $report 'cc-must-not-be-called.exe'
    Write-Log 'Core tests use a Windows-only PATH and unavailable Zig/C compiler paths.'

    $hello = Join-Path $examples 'hello.niron'
    $control = Join-Path $examples 'control.nrn'
    $turing = Join-Path $examples 'turing.niron'
    $buffers = Join-Path $examples 'buffers.nrn'
    $outputs = Join-Path $report 'standalone apps'
    New-Item -ItemType Directory -Path $outputs | Out-Null
    $helloExe = Join-Path $outputs 'hello.exe'
    $controlExe = Join-Path $outputs 'control.exe'
    $null = Invoke-Checked version $compiler @('--version')
    $null = Invoke-Checked help $compiler @('help', 'prnt')
    $json = Invoke-Checked check-json $compiler @('check', $hello, '--json')
    if ($json -and -not (Get-Content -LiteralPath $json -Raw | ConvertFrom-Json).ok) {
        throw 'check --json did not report success'
    }
    $null = Invoke-Checked format-hello $compiler @('format', $hello, '--check')
    $null = Invoke-Checked format-control $compiler @('format', $control, '--check')
    $null = Invoke-Checked build-hello $compiler @('build', $hello, '-o', $helloExe)
    $null = Invoke-Checked build-control $compiler @('build', $control, '-o', $controlExe)
    $null = Invoke-Checked execute-hello $helloExe -Stdout "Hello from Niron!`n42`n"
    $one = -join ([char[]](0x43e, 0x434, 0x438, 0x43d))
    $null = Invoke-Checked execute-control $controlExe -Stdout "0`n$one`n2`n"
    $null = Invoke-Checked run-turing $compiler @('run', $turing) -Stdout "1`n0`n0`n0`n"
    $null = Invoke-Checked run-buffers $compiler @('run', $buffers) -Stdout "1025`n42`n"
    $fileExample = Join-Path $examples 'files.nrn'
    $expectedBytes = [byte[]](0, 10, 13, 42, 255)
    [IO.File]::WriteAllBytes((Join-Path $report 'niron-input.bin'), $expectedBytes)
    $fileResult = Invoke-Checked run-files $compiler @('run', $fileExample) -Stdout "ok`n"
    $fileOutput = Join-Path $report 'niron-output.bin'
    if ($fileResult) {
        try {
            $actualBytes = [IO.File]::ReadAllBytes($fileOutput)
            if ([Convert]::ToBase64String($actualBytes) -cne [Convert]::ToBase64String($expectedBytes)) {
                throw 'File example did not preserve the input bytes'
            }
            $script:passed++
            Write-Log 'PASS file-bytes'
        } catch {
            $script:failed++
            Write-Log "FAIL file-bytes: $($_.Exception.Message)"
        }
    } else {
        $script:skipped++
        Write-Log 'SKIP file-bytes: file example failed'
    }
    $core = Join-Path $examples 'core.nrn'
    $greeting = (-join ([char[]](0x41f, 0x440, 0x438, 0x432, 0x435, 0x442))) + ', ' +
        (-join ([char[]](0x43c, 0x438, 0x440))) + [char]::ConvertFromUtf32(0x1f33f) + '!!!'
    $null = Invoke-Checked run-core $compiler @('run', $core) -Stdout "$greeting`n15`n27`n42`n0.75`n"
    $coreTests = Join-Path $examples 'core-tests.nrn'
    $expectedTests = "PASS unicode_lengths`nPASS integer_list`nPASS fractional_arithmetic`nPASS list_growth`nPASS numeric_conversions`nPASS scoped_borrowing`nPASS implicit_borrowing`nPASS range_loops`n8 passed, 0 failed`n"
    $null = Invoke-Checked run-core-tests $compiler @('test', $coreTests) -Stdout $expectedTests
    $baseline = Invoke-Checked behavior-baseline $compiler @('test', $coreTests, '--json')
    if ($baseline) {
        $compared = Invoke-Checked behavior-compare $compiler @('test', $coreTests, '--against', $baseline, '--json')
        if ($compared) {
            $comparison = ([IO.File]::ReadAllText($compared, $utf8) | ConvertFrom-Json).comparison
            if (-not $comparison.ok -or @($comparison.cases).Count -ne 8 -or
                @($comparison.cases | Where-Object { $_.status -cne 'unchanged' }).Count -ne 0) {
                throw 'unexpected behavior comparison result'
            }
        }
    }
    $loopSource = Join-Path $examples 'loops.nrn'
    $null = Invoke-Checked format-style $compiler @('format', $loopSource, '--check', '--style', 'short')
    foreach ($mode in @('none', 'speed', 'size')) {
        $loopExe = Join-Path $outputs ("loops-$mode.exe")
        $built = Invoke-Checked "build-opt-$mode" $compiler @('build', $loopSource, '--opt', $mode, '-o', $loopExe)
        if ($built) {
            $null = Invoke-Checked "run-opt-$mode" $loopExe -Stdout "8`n4`n"
        }
    }
    $null = Invoke-Checked run-hello $compiler @('run', $hello) -Stdout "Hello from Niron!`n42`n"
    $null = Invoke-Checked launch-hello $compiler @('launch', '--', $hello) -Stdout "Hello from Niron!`n42`n"
    $null = Invoke-Checked direct-control $compiler @($control) -Stdout "0`n$one`n2`n"

    $invalid = Join-Path $report 'bad-indent.nrn'
    [IO.File]::WriteAllText($invalid, "fn main`n  print(1)`n", $utf8)
    $json = Invoke-Checked invalid-source $compiler @('check', $invalid, '--json') -Exit 1
    if ($json -and (Get-Content -LiteralPath $json -Raw | ConvertFrom-Json).diagnostics[0].code -ne 'E001') {
        throw 'unexpected diagnostic for invalid indentation'
    }
    $null = Invoke-Checked invalid-format $compiler @('format', $invalid) -Exit 1 -StderrContains 'E001'
    $null = Invoke-Checked invalid-launch $compiler @($invalid) -Exit 1 -StderrContains 'E001'
    $fault = Join-Path $report 'division-by-zero.nrn'
    [IO.File]::WriteAllText($fault, "fn main`n    print(1 / 0)`n", $utf8)
    $null = Invoke-Checked runtime-error $compiler @('run', $fault) -Exit 1 -StderrContains 'R002'

    $library = Join-Path $interop 'niron_demo_bridge.lib'
    Copy-Item -LiteralPath (Join-Path $interop 'niron_demo_bridge.dll'), (Join-Path $interop 'Bridge.java') -Destination $outputs
    $native = Join-Path $interop 'native.nrn'
    $nativeExe = Join-Path $outputs 'native.exe'
    $null = Invoke-Checked ffi-unresolved $compiler @('build', $native, '-o', $nativeExe) -Exit 2 -StderrContains 'sample_add'
    $null = Invoke-Checked ffi-build $compiler @('build', $native, '-o', $nativeExe, '--library', $library)
    $null = Invoke-Checked ffi-rust $nativeExe -Stdout "42`n"
    $layoutSource = Join-Path $examples 'record-layout.nrn'
    $layoutReport = Invoke-Checked record-layout $compiler @('abi', $layoutSource, '--target', 'windows-x64')
    if ($layoutReport) {
        $interface = [IO.File]::ReadAllText($layoutReport, $utf8) | ConvertFrom-Json
        if (-not $interface.ok -or $interface.records[0].size -ne 32 -or
            $interface.records[0].alignment -ne 8 -or $interface.records[0].fields[1].offset -ne 8 -or
            $interface.imports[0].symbol -cne 'sample_mix') {
            throw 'unexpected scalar record layout or ABI inventory'
        }
    }
    $fieldBorrowSource = Join-Path $examples 'field-borrows.nrn'
    $null = Invoke-Checked record-field-borrows $compiler @('run', $fieldBorrowSource) -Stdout "11`n22`n33`n2`n"
    $ownedRecordSource = Join-Path $examples 'owned-records.nrn'
    $null = Invoke-Checked record-owners $compiler @('run', $ownedRecordSource) -Stdout "1`n65`nlabel!`n0`n1`n"
    $moduleRecordSource = Join-Path $examples 'module-records.nrn'
    $null = Invoke-Checked record-modules $compiler @('run', $moduleRecordSource) -Stdout "40`nhello`n"
    $textRecordSource = Join-Path $examples 'text-records.nrn'
    $null = Invoke-Checked record-text $compiler @('run', $textRecordSource) -Stdout "hello!`nreplacement!`nhello!?`nhello!?`n"
    $nestedSource = Join-Path $examples 'nested-records.nrn'
    $null = Invoke-Checked record-nested $compiler @('run', $nestedSource) -Stdout "40`n41`n42`n"
    $recordSource = Join-Path $examples 'records.nrn'
    $null = Invoke-Checked record-values $compiler @('run', $recordSource) -Stdout "40`n44`n2.5`ntrue`n"
    $floatExe = Join-Path $outputs 'float.exe'
    $floatSource = Join-Path $interop 'float.nrn'
    $null = Invoke-Checked ffi-build-float $compiler @('build', $floatSource, '-o', $floatExe, '--library', $library)
    $null = Invoke-Checked ffi-float $floatExe -Stdout "8.25`n"

    $env:PATH = $original['PATH']
    foreach ($adapter in @(
        @{ Name = 'python'; Tool = 'python.exe'; Variable = 'NIRON_PYTHON'; Expected = "7`n" },
        @{ Name = 'java'; Tool = 'java.exe'; Variable = 'NIRON_JAVA'; Expected = "3`n" }
    )) {
        $interpreter = Find-Interpreter $adapter.Variable $adapter.Tool
        if (-not $interpreter) {
            if ($env:NIRON_CHECK_CI -eq '--ci') {
                $script:failed++
                Write-Log "FAIL $($adapter.Name) adapter: interpreter missing on CI"
            } else {
                $script:skipped++
                Write-Log "SKIP $($adapter.Name) adapter: $($adapter.Tool) is not installed"
            }
            continue
        }
        [Environment]::SetEnvironmentVariable($adapter.Variable, $interpreter)
        $exe = Join-Path $outputs "$($adapter.Name).exe"
        $source = Join-Path $interop "$($adapter.Name).nrn"
        $null = Invoke-Checked "$($adapter.Name)-version" $interpreter @('--version')
        $null = Invoke-Checked "ffi-build-$($adapter.Name)" $compiler @('build', $source, '-o', $exe, '--library', $library)
        $null = Invoke-Checked "ffi-$($adapter.Name)" $exe -Stdout $adapter.Expected
    }
} catch {
    $script:failed++
    Write-Log "FAIL suite: $($_.Exception.Message)"
    [IO.File]::WriteAllText((Join-Path $report 'suite-error.txt'), ($_ | Format-List * -Force | Out-String), $utf8)
} finally {
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, $original[$name]) }
    Write-Log "Result: $script:passed passed, $script:failed failed, $script:skipped skipped"
    $archive = Join-Path $root "Niron-Check-$timestamp-$PID.zip"
    try {
        Compress-Archive -Path (Join-Path $report '*.txt') -DestinationPath $archive
    } catch {
        $archive = "$report.zip"
        Compress-Archive -Path (Join-Path $report '*.txt') -DestinationPath $archive
    }
    Write-Host "Send this ZIP: $archive"
    Write-Host "Raw logs: $report"
}
if ($script:failed) { exit 1 }
exit 0
