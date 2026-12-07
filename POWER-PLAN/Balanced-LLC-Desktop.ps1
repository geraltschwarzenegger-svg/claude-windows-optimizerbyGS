param([switch]$Activate)

$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    throw 'Windows is required.'
}

$powercfg = Join-Path ([Environment]::GetFolderPath([Environment+SpecialFolder]::System)) 'powercfg.exe'
$balanced = '381b4222-f694-41f0-9685-ff5bb260df2e'
$scheme = [Guid]::NewGuid().ToString()
function Invoke-PowerCfg {
    & $powercfg @args | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw ('powercfg exited with code ' + $LASTEXITCODE + ': ' + ($args -join ' '))
    }
}

# Desktop branch of LLC Playbook 1.0, Configuration/Core/System/Power.yml.
Invoke-PowerCfg /duplicatescheme $balanced $scheme
try {
    Invoke-PowerCfg /changename $scheme 'Balanced (LLC)' 'Balanced scheme modified for AC performance; DC unchanged.'
    Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR PERFINCPOL 2
    Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR PERFDECPOL 1
    Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR CPMINCORES 50
    Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR CPMINCORES1 100
    Invoke-PowerCfg /setacvalueindex $scheme SUB_PCIEXPRESS ASPM 0
} catch {
    $configureError = $_
    try {
        Invoke-PowerCfg /delete $scheme
    } catch {
        Write-Warning ("Could not remove the incomplete scheme " + $scheme + ": " + $_.Exception.Message)
    }
    throw $configureError
}

Write-Output ("Balanced (LLC): " + $scheme)
if ($Activate) {
    Invoke-PowerCfg /setactive $scheme
}
