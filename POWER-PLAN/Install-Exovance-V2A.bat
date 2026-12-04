@echo off
setlocal EnableExtensions
title Install Exovance V2A Power Plan

net session >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Запустите этот файл от имени администратора (ПКМ - Запуск от имени администратора).
    pause
    exit /b 1
)

set "SCRIPT_DIR=%~dp0"
set "POW_FILE=%SCRIPT_DIR%EXOVANCE-V2A.pow"

if not exist "%POW_FILE%" (
    echo [ERROR] Не найден файл "%POW_FILE%"
    pause
    exit /b 1
)

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
    "$ErrorActionPreference = 'Stop';" ^
    "$pow = $env:POW_FILE;" ^
    "$dir = $env:SCRIPT_DIR;" ^
    "$activeRaw = (& powercfg.exe /getactivescheme | Out-String);" ^
    "if ($activeRaw -notmatch '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})') { throw 'Не удалось определить активную схему питания.' };" ^
    "$beforeGuid = $matches[1];" ^
    "$stamp = Get-Date -Format 'yyyyMMdd-HHmmss';" ^
    "$backup = Join-Path $dir ('backup-before-v2a-' + $stamp + '.pow');" ^
    "& powercfg.exe /export $backup $beforeGuid | Out-Null;" ^
    "if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $backup) -or (Get-Item -LiteralPath $backup).Length -le 0) { throw 'Ошибка создания резервной копии текущей схемы. Установка отменена.' };" ^
    "Write-Host ('[OK] Резервная копия сохранена: ' + $backup) -ForegroundColor Green;" ^
    "$impOut = (& powercfg.exe /import $pow | Out-String);" ^
    "if ($LASTEXITCODE -ne 0 -or $impOut -notmatch '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})') { throw ('Ошибка импорта схемы: ' + $impOut) };" ^
    "$newGuid = $matches[1];" ^
    "& powercfg.exe /changename $newGuid 'Exovance V2A' 'Hybrid Low-Latency Plan (AC: 420Hz + 4K/8K USB + P-Core Priority + ASPM Off; DC: Safe Laptop Battery)' | Out-Null;" ^
    "& powercfg.exe /setactive $newGuid | Out-Null;" ^
    "if ($LASTEXITCODE -ne 0) { throw 'Не удалось активировать схему Exovance V2A.' };" ^
    "$verifyRaw = (& powercfg.exe /getactivescheme | Out-String);" ^
    "if ($verifyRaw -notmatch [regex]::Escape($newGuid)) { throw ('Проверка не пройдена: ' + $verifyRaw) };" ^
    "Write-Host ('[OK] Схема Exovance V2A активирована: ' + $newGuid) -ForegroundColor Cyan;" ^
    "Write-Host ('Стандартные схемы Windows сохранены (для отката: powercfg /setactive ' + $beforeGuid + ').')"

if errorlevel 1 (
    echo.
    echo [FAILED] Установка завершилась с ошибкой.
    pause
    exit /b 1
)

echo.
pause
exit /b 0
