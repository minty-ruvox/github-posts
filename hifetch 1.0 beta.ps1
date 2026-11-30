param(
    [switch]$NoColor
)

$ErrorActionPreference = 'Stop'
$os = Get-CimInstance -ClassName Win32_OperatingSystem
if ([int]$os.BuildNumber -lt 22000) {
    throw 'hifetch 1.0 beta requires Windows 11.'
}

$cpu = Get-CimInstance -ClassName Win32_Processor |
    Select-Object -First 1 -ExpandProperty Name
$drive = Get-CimInstance -ClassName Win32_LogicalDisk `
    -Filter "DeviceID='$env:SystemDrive'"
if (-not $drive -or -not $drive.Size) {
    throw "Could not read disk information for $env:SystemDrive."
}

$memoryTotal = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)
$memoryUsed = [math]::Round(
    ($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / 1MB,
    1
)
$diskUsed = [math]::Round(($drive.Size - $drive.FreeSpace) / 1GB, 1)
$diskTotal = [math]::Round($drive.Size / 1GB, 1)
$diskPercent = [math]::Round(
    (($drive.Size - $drive.FreeSpace) / $drive.Size) * 100
)
$uptime = (Get-Date) - $os.LastBootUpTime
$osName = $os.Caption -replace '^Microsoft ', ''

$logo = @(
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    '          ##########################  ##########################'
    ''
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
    '          ##########################   #########################'
)

function Write-HifetchLine {
    param(
        [string]$Text,
        [ConsoleColor]$Color = [ConsoleColor]::Gray
    )

    if ($NoColor) {
        [Console]::WriteLine($Text)
    }
    else {
        Write-Host $Text -ForegroundColor $Color
    }
}

foreach ($line in $logo) {
    Write-HifetchLine $line Blue
}

Write-HifetchLine ''
Write-HifetchLine "$env:USERNAME@$env:COMPUTERNAME" Red
Write-HifetchLine ('-' * 30) Yellow
Write-HifetchLine "OS       $osName"
Write-HifetchLine "Kernel   $($os.Version)"
Write-HifetchLine (
    'Uptime   {0}d {1}h {2}m' -f $uptime.Days, $uptime.Hours, $uptime.Minutes
)
Write-HifetchLine "CPU      $cpu"
Write-HifetchLine "Memory   $memoryUsed GiB / $memoryTotal GiB"
Write-HifetchLine "Disk     $diskUsed GiB / $diskTotal GiB ($diskPercent%)"
Write-HifetchLine "Shell    PowerShell $($PSVersionTable.PSVersion)"
