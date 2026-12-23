@echo off
chcp 65001 >nul
cd /d "%~dp0"
if exist "TakedaLive.exe" (
    start "" "TakedaLive.exe" %*
) else if exist "target\release\takedalive.exe" (
    start "" "target\release\takedalive.exe" %*
) else (
    echo 未找到 TakedaLive.exe，正在尝试使用 cargo 构建...
    cargo build --release
    if %errorlevel% equ 0 (
        start "" "target\release\takedalive.exe" %*
    ) else (
        pause
    )
)
