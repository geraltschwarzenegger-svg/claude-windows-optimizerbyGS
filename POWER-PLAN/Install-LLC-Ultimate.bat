@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "EXOVANCE_POW_BAT=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; $chunks=[IO.File]::ReadAllText($env:EXOVANCE_POW_BAT) -split '(?m)^:PowerShell\r?$',2; & ([ScriptBlock]::Create($chunks[1]))"
set "RESULT=%ERRORLEVEL%"
echo.
pause
exit /b %RESULT%

:PowerShell
$ErrorActionPreference = 'Stop'
$root = Split-Path -LiteralPath $env:EXOVANCE_POW_BAT
$file = Join-Path $root 'LLC_Ultimate.pow'
$target = 'b7a99bac-89ff-4cd7-9e97-d518a3ccdd43'
$name = 'LLC Ultimate'
$guidPattern = '[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}'
$powercfg = Join-Path ([Environment]::SystemDirectory) 'powercfg.exe'

function PowerCfg {
    $output = & $powercfg @args
    if ($LASTEXITCODE -ne 0) { throw ('powercfg failed: ' + ($args[0]) + ' (exit ' + $LASTEXITCODE + ')') }
    $output
}

function ActiveGuid {
    $match = [regex]::Match((PowerCfg /getactivescheme | Out-String), $guidPattern, 'IgnoreCase')
    if (!$match.Success) { throw 'Could not read the active power plan.' }
    $match.Value
}

try {
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Keep LLC_Ultimate.pow in the same folder as this BAT." }
    $user = New-Object Security.Principal.WindowsPrincipal ([Security.Principal.WindowsIdentity]::GetCurrent())
    if (!$user.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw 'Right-click this BAT and select Run as administrator.' }

    $entry = @(PowerCfg /list | Where-Object { $_ -match [regex]::Escape($target) })
    if ($entry.Count -gt 1 -or ($entry.Count -eq 1 -and $entry[0] -notmatch ('\(' + [regex]::Escape($name) + '\)\s*\*?\s*$'))) {
        throw 'The requested GUID already belongs to a different power plan. Nothing was changed.'
    }
    $before = ActiveGuid
    if ($before -eq $target) { Write-Host "$name is already active."; exit 0 }

    $folder = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Exovance\power-backups'
    [void][IO.Directory]::CreateDirectory($folder)
    $backup = Join-Path $folder ('before-' + [Guid]::NewGuid().ToString() + '.pow')
    PowerCfg /export $backup $before | Out-Null
    if ((Get-Item -LiteralPath $backup).Length -le 0) { throw 'The backup is empty. Nothing was changed.' }

    $imported = $false
    try {
        if ($entry.Count -eq 0) {
            PowerCfg /import $file $target | Out-Null
            $imported = $true
            PowerCfg /changename $target $name | Out-Null
        }
        PowerCfg /setactive $target | Out-Null
        if ((ActiveGuid) -ne $target) { throw 'Windows did not confirm the selected power plan.' }
    } catch {
        $originalError = $_
        try {
            if ((ActiveGuid) -ne $before) { PowerCfg /setactive $before | Out-Null }
            if ((ActiveGuid) -ne $before) { throw 'Windows did not restore the previous plan.' }
            if ($imported) { PowerCfg /delete $target | Out-Null }
        } catch {
            Write-Warning "Rollback was incomplete. Backup: $backup. $($_.Exception.Message)"
        }
        throw $originalError
    }
    Write-Host "Active power plan: $name"
    Write-Host "Previous power plan backup: $backup"
    Write-Host "To reactivate the previous plan: powercfg /setactive $before"
    exit 0
} catch {
    Write-Host $_.Exception.Message
    exit 1
}
