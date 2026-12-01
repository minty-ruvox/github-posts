param(
    [switch]$NoColor
)

$ErrorActionPreference = 'Stop'
$os = Get-CimInstance -ClassName Win32_OperatingSystem
if ([version]$os.Version -lt [version]'10.0') {
    throw 'hifetch 10 requires Windows 10 or later.'
}

$fastfetch = Get-Command -Name fastfetch -CommandType Application -ErrorAction SilentlyContinue
if (-not $fastfetch) {
    throw 'Fastfetch is required but was not found in PATH.'
}

$fastfetchArgs = @('--structure', 'GPU:CPU:Memory:Uptime:OS:Kernel:WM:DE')
if ($NoColor -or -not [string]::IsNullOrEmpty($env:NO_COLOR) -or [Console]::IsOutputRedirected) {
    $fastfetchArgs += '--pipe'
}

& $fastfetch.Source @fastfetchArgs
if ($LASTEXITCODE -ne 0) {
    throw "Fastfetch exited with code $LASTEXITCODE."
}
