param(
    [string]$ExePath = ""
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($ExePath)) {
    $candidates = @(
        (Join-Path $PSScriptRoot "..\src-tauri\target\release\qrdrop.exe"),
        (Join-Path $PSScriptRoot "..\qrdrop.exe"),
        (Join-Path $env:LOCALAPPDATA "Programs\QRDrop\qrdrop.exe")
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) {
            $ExePath = (Resolve-Path $c).Path
            break
        }
    }
}

if ([string]::IsNullOrWhiteSpace($ExePath) -or -not (Test-Path $ExePath)) {
    Write-Error "Не найден qrdrop.exe. Укажите путь: .\install-context-menu.ps1 -ExePath 'C:\путь\к\qrdrop.exe'"
    exit 1
}

$baseKey = "HKCU:\Software\Classes\*\shell\QRDrop"
$cmdKey = "$baseKey\command"

New-Item -Path $baseKey -Force | Out-Null
Set-ItemProperty -Path $baseKey -Name "(Default)" -Value "Отправить на телефон (QR)"
Set-ItemProperty -Path $baseKey -Name "Icon" -Value "`"$ExePath`",0"
Set-ItemProperty -Path $baseKey -Name "MultiSelectModel" -Value "Player"

New-Item -Path $cmdKey -Force | Out-Null
Set-ItemProperty -Path $cmdKey -Name "(Default)" -Value "`"$ExePath`" `"%1`""

Write-Host "Готово! Пункт 'Отправить на телефон (QR)' добавлен в контекстное меню Проводника." -ForegroundColor Green
Write-Host "На Windows 11 он находится в разделе 'Показать дополнительные параметры' (или Shift + ПКМ)." -ForegroundColor DarkGray
Write-Host "EXE: $ExePath" -ForegroundColor DarkGray
