@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "EXOVANCE_LLC_INSTALLER=%~f0"
set "EXOVANCE_LLC_ELEVATED="
if /i "%~1"=="--elevated" set "EXOVANCE_LLC_ELEVATED=1"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; $sections=[IO.File]::ReadAllText($env:EXOVANCE_LLC_INSTALLER) -split '(?m)^:PowerShell\r?$',2; & ([ScriptBlock]::Create($sections[1]))"
set "EXOVANCE_LLC_EXIT=%ERRORLEVEL%"
if "%EXOVANCE_LLC_EXIT%"=="10" exit /b 0
echo.
pause
exit /b %EXOVANCE_LLC_EXIT%

:PowerShell
$ErrorActionPreference = 'Stop'
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    if ($env:EXOVANCE_LLC_ELEVATED -eq '1') { throw 'Administrator rights are required.' }
    Start-Process -FilePath $env:EXOVANCE_LLC_INSTALLER -ArgumentList '--elevated' -Verb RunAs
    exit 10
}

$powercfg = Join-Path ([Environment]::GetFolderPath([Environment+SpecialFolder]::System)) 'powercfg.exe'
$balanced = '381b4222-f694-41f0-9685-ff5bb260df2e'
$scheme = '115e11f1-1a07-4865-ad47-ab7972aa6750'
$name = 'Balanced (LLC)'
$guidPattern = '[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}'

function Invoke-PowerCfg {
    & $powercfg @args | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw ('powercfg exited with code ' + $LASTEXITCODE + ': ' + ($args -join ' '))
    }
}

function Get-ActivePowerGuid {
    $text = & $powercfg /getactivescheme | Out-String
    if ($LASTEXITCODE -ne 0 -or $text -notmatch $guidPattern) {
        throw 'Cannot read the active power scheme.'
    }
    return $Matches[0]
}

$schemes = & $powercfg /list
if ($LASTEXITCODE -ne 0) { throw 'Cannot list power schemes.' }
$existing = @($schemes | Where-Object { $_ -match [regex]::Escape($scheme) })
if ($existing.Count -gt 0 -and $existing[0] -notmatch ('\(' + [regex]::Escape($name) + '\)\s*\*?\s*$')) {
    throw 'The Balanced (LLC) GUID belongs to a different or incomplete scheme.'
}
$before = Get-ActivePowerGuid
$directory = Join-Path ([Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)) 'Exovance\power-backups'
[void][IO.Directory]::CreateDirectory($directory)
$backup = Join-Path $directory ('power-before-' + [Guid]::NewGuid().ToString() + '.pow')
Invoke-PowerCfg /export $backup $before
if (-not [IO.File]::Exists($backup) -or (Get-Item -LiteralPath $backup).Length -eq 0) {
    throw 'The previous power scheme could not be backed up.'
}

# Desktop branch of LLC Playbook 1.0, Configuration/Core/System/Power.yml.
if ($existing.Count -eq 0) {
    Invoke-PowerCfg /duplicatescheme $balanced $scheme
    try {
        Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR PERFINCPOL 2
        Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR PERFDECPOL 1
        Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR CPMINCORES 50
        Invoke-PowerCfg /setacvalueindex $scheme SUB_PROCESSOR CPMINCORES1 100
        Invoke-PowerCfg /setacvalueindex $scheme SUB_PCIEXPRESS ASPM 0
        Invoke-PowerCfg /changename $scheme $name 'Desktop AC profile from LLC Playbook 1.0'
    } catch {
        $configureError = $_
        try {
            Invoke-PowerCfg /delete $scheme
        } catch {
            Write-Warning ("Could not remove the incomplete scheme " + $scheme + ": " + $_.Exception.Message)
        }
        throw $configureError
    }
}
Invoke-PowerCfg /setactive $scheme
if ((Get-ActivePowerGuid) -ne $scheme) { throw 'Windows reported a different active power scheme.' }
Write-Host ('Active scheme: ' + $name)
Write-Host ('Previous scheme backup: ' + $backup)
