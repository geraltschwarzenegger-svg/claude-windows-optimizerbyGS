@echo off
setlocal EnableExtensions DisableDelayedExpansion
title EXOVANCE Device Tweaker v2.5

set "ROOT=%~dp0"
set "SCRIPT=%ROOT%Exovance-DeviceTweaker-v2.ps1"
set "CORE=%ROOT%Exovance.Core.ps1"
set "PCIIDS=%ROOT%pci.ids"
set "LOGFILE=%ROOT%logs\logging.txt"

:: Always resolve native 64-bit Windows PowerShell 5.1 (even when started from 32-bit cmd)
set "PS=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if defined PROCESSOR_ARCHITEW6432 set "PS=%SystemRoot%\Sysnative\WindowsPowerShell\v1.0\powershell.exe"

:: Fast non-interactive modes first (/check and /help must never elevate or pause)
if /i "%~1"=="/check" goto :Check
if /i "%~1"=="-check" goto :Check
if /i "%~1"=="/help"  goto :Help
if /i "%~1"=="-help"  goto :Help
if /i "%~1"=="-h"     goto :Help
if /i "%~1"=="/?"     goto :Help

:: Verify required runtime & companion files
if not exist "%PS%" (
    echo [EXOVANCE][ERROR] Windows PowerShell 5.1 x64 not found: "%PS%"
    set "EXOVANCE_EXIT=3"
    goto :FailExit
)
if not exist "%SCRIPT%" (
    echo [EXOVANCE][ERROR] Main script missing: "%SCRIPT%"
    set "EXOVANCE_EXIT=5"
    goto :FailExit
)
if not exist "%CORE%" (
    echo [EXOVANCE][ERROR] Core module missing: "%CORE%"
    set "EXOVANCE_EXIT=6"
    goto :FailExit
)

:: Switch console to UTF-8 for clean RU/EN diagnostics
chcp 65001 >nul 2>&1

:: Check Administrator privileges (auto-elevate cleanly when started interactively)
"%PS%" -NoProfile -NonInteractive -Command "if (([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { exit 0 } else { exit 1 }"
if errorlevel 1 (
    if "%EXOVANCE_NO_ELEVATE%"=="1" (
        echo [EXOVANCE][ERROR] Administrator privileges are required.
        set "EXOVANCE_EXIT=2"
        goto :FailExit
    )
    echo [EXOVANCE] Requesting Administrator privileges ^(UAC^)...
    set "EXOVANCE_SELF=%~f0"
    set "EXOVANCE_DIR=%ROOT%"
    set "EXOVANCE_ARGS=%*"
    "%PS%" -NoLogo -NoProfile -Command "if ([string]::IsNullOrWhiteSpace($env:EXOVANCE_ARGS)) { Start-Process -FilePath $env:EXOVANCE_SELF -WorkingDirectory $env:EXOVANCE_DIR -Verb RunAs } else { Start-Process -FilePath $env:EXOVANCE_SELF -WorkingDirectory $env:EXOVANCE_DIR -Verb RunAs -ArgumentList $env:EXOVANCE_ARGS }" 2>nul
    if errorlevel 1 (
        echo [EXOVANCE][ERROR] UAC elevation was cancelled or failed. Right-click RUN-EXOVANCE-V2.bat -^> Run as administrator.
        set "EXOVANCE_EXIT=2"
        goto :FailExit
    )
    exit /b 0
)

:: Map friendly BAT flags to PowerShell parameters while keeping arbitrary passthrough
set "PS_ARGS="
:ParseArgs
if "%~1"=="" goto :AfterParse
if /i "%~1"=="/nologs" (
    set "PS_ARGS=%PS_ARGS% -DisableLogs"
    shift
    goto :ParseArgs
)
if /i "%~1"=="/debug" (
    set "PS_ARGS=%PS_ARGS% -DebugFunctions"
    shift
    goto :ParseArgs
)
set "PS_ARGS=%PS_ARGS% %1"
shift
goto :ParseArgs

:AfterParse
echo.
echo ============================================================================
echo   EXOVANCE DEVICE TWEAKER v2.5  ^|  Windows PowerShell 5.1 x64  ^|  ADMIN
echo   100%% User-Mode ^(No KDU / No Kernel Drivers / No PCI register access by default^)
echo ============================================================================
if not exist "%PCIIDS%" (
    echo [EXOVANCE][WARN] Optional pci.ids database missing; PCI vendor names will use fallback labels.
)
echo [EXOVANCE] Starting diagnostic scan ^& UI...
echo.

"%PS%" -NoLogo -NoProfile -STA -ExecutionPolicy Bypass -File "%SCRIPT%"%PS_ARGS%
set "EXOVANCE_EXIT=%ERRORLEVEL%"

if not "%EXOVANCE_EXIT%"=="0" goto :FailExit
exit /b 0

:Check
if not exist "%PS%" exit /b 3
if not exist "%SCRIPT%" exit /b 5
if not exist "%CORE%" exit /b 6
"%PS%" -NoLogo -NoProfile -STA -ExecutionPolicy Bypass -File "%SCRIPT%" -Check
exit /b %ERRORLEVEL%

:Help
chcp 65001 >nul 2>&1
echo EXOVANCE Device Tweaker v2.5 Launcher
echo.
echo Usage:
echo   RUN-EXOVANCE-V2.bat             Launch GUI ^(auto-requests Administrator UAC^)
echo   RUN-EXOVANCE-V2.bat /check      Syntax ^& host prerequisite check ^(no GUI, no logs, no writes^)
echo   RUN-EXOVANCE-V2.bat /nologs     Launch GUI without writing session logs
echo   RUN-EXOVANCE-V2.bat /debug      Launch GUI with function timing diagnostics
echo   RUN-EXOVANCE-V2.bat /help       Show this help message
echo.
echo Exit codes:
echo   0 = Success
echo   1 = Runtime / apply error ^(see logs\logging.txt^)
echo   2 = Prerequisite / UAC elevation error
echo   3 = Windows PowerShell 5.1 x64 not found
echo   5 = Exovance-DeviceTweaker-v2.ps1 missing
echo   6 = Exovance.Core.ps1 missing
exit /b 0

:FailExit
echo.
echo ============================================================================
echo [EXOVANCE][FAILED] Process exited with code %EXOVANCE_EXIT%.
if "%EXOVANCE_EXIT%"=="2" echo   Reason: Host prerequisite check or Administrator elevation failed.
if "%EXOVANCE_EXIT%"=="3" echo   Reason: Windows PowerShell 5.1 x64 executable was not found.
if "%EXOVANCE_EXIT%"=="5" echo   Reason: Exovance-DeviceTweaker-v2.ps1 is missing from "%ROOT%".
if "%EXOVANCE_EXIT%"=="6" echo   Reason: Exovance.Core.ps1 is missing from "%ROOT%".
if exist "%LOGFILE%" echo   Diagnostic log: "%LOGFILE%"
echo ============================================================================
if not "%EXOVANCE_RUST_FRONTEND%"=="1" pause
exit /b %EXOVANCE_EXIT%
