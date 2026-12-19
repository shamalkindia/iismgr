$ErrorActionPreference = 'Stop'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path $vswhere)) {
    throw 'Visual Studio Installer was not found. Install Visual Studio 2022 Build Tools with the C++ workload.'
}

$installPath = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $installPath) {
    throw 'The MSVC x64/x86 C++ tools are not installed. Add the Desktop development with C++ workload.'
}

$devCmd = Join-Path $installPath 'Common7\Tools\VsDevCmd.bat'
$commandLine = '"{0}" -arch=x64 -host_arch=x64 && set' -f $devCmd
$environment = & $env:ComSpec /d /c $commandLine
if ($LASTEXITCODE -ne 0) {
    throw "VsDevCmd.bat failed with exit code $LASTEXITCODE."
}

foreach ($entry in $environment) {
    if ($entry -match '^([^=]+)=(.*)$') {
        [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process')
    }
}

$commands = @(
    @('fmt', '--check'),
    @('test'),
    @('clippy', '--all-targets', '--', '-D', 'warnings')
)
foreach ($command in $commands) {
    Write-Host "> cargo $($command -join ' ')" -ForegroundColor Cyan
    & cargo @command
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }
}
