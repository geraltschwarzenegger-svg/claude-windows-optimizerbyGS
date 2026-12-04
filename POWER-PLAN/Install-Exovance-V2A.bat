@echo off
setlocal EnableExtensions
title Install Exovance V2A Power Plan

net session >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Right-click this file and select "Run as administrator".
    echo.
    pause
    exit /b 1
)

set "EXOVANCE_DIR=%~dp0"
set "EXOVANCE_POW=%EXOVANCE_DIR%EXOVANCE-V2A.pow"

if not exist "%EXOVANCE_POW%" (
    echo [ERROR] Power plan file not found: "%EXOVANCE_POW%"
    echo Make sure Install-Exovance-V2A.bat and EXOVANCE-V2A.pow are in the SAME folder.
    echo.
    pause
    exit /b 1
)

echo Importing EXOVANCE-V2A.pow...
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ErrorActionPreference='Stop'; $pow=$env:EXOVANCE_POW; $dir=$env:EXOVANCE_DIR; $act=(& powercfg /getactivescheme | Out-String); if($act -notmatch '([0-9a-fA-F-]{36})'){throw 'Cannot detect active scheme'}; $old=$matches[1]; $bak=Join-Path $dir ('backup-before-v2a-'+(Get-Date -Format 'yyyyMMdd-HHmmss')+'.pow'); & powercfg /export $bak $old | Out-Null; if($LASTEXITCODE -ne 0){throw 'Backup export failed'}; Write-Host ('[OK] Backup: '+$bak) -ForegroundColor Green; $imp=(& powercfg /import $pow | Out-String); if($LASTEXITCODE -ne 0 -or $imp -notmatch '([0-9a-fA-F-]{36})'){throw ('Import failed: '+$imp)}; $guid=$matches[1]; & powercfg /changename $guid 'Exovance V2A' 'Hybrid Low-Latency Plan (AC: 420Hz + 4K/8K USB + P-Core Priority + ASPM Off; DC: Safe Battery)' | Out-Null; & powercfg /setactive $guid | Out-Null; if($LASTEXITCODE -ne 0){throw 'SetActive failed'}; $ver=(& powercfg /getactivescheme | Out-String); if($ver -notmatch [regex]::Escape($guid)){throw ('Verify failed: '+$ver)}; Write-Host ('[OK] Exovance V2A ACTIVE: '+$guid) -ForegroundColor Cyan; Write-Host ('Rollback command: powercfg /setactive '+$old)"
if errorlevel 1 (
    echo.
    echo [FAILED] Installation returned an error.
    pause
    exit /b 1
)

echo.
pause
exit /b 0
