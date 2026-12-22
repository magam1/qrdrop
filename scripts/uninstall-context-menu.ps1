$ErrorActionPreference = "Stop"

$baseKey = "HKCU:\Software\Classes\*\shell\QRDrop"
if (Test-Path $baseKey) {
    Remove-Item -Path $baseKey -Recurse -Force
    Write-Host "Пункт 'Отправить на телефон (QR)' удалён из контекстного меню." -ForegroundColor Green
} else {
    Write-Host "Запись в контекстном меню не найдена." -ForegroundColor Yellow
}
