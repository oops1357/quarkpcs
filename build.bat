@echo off
setlocal

cd /d "%~dp0"

echo ================================================
echo        QuarkPCS Build Script
echo ================================================
echo.

:: =======================================
:: Check Node.js
:: =======================================
echo [1/3] Check Node.js...
where node >nul 2>nul
if %errorlevel% neq 0 (
    echo [ERROR] Node.js not found!
    echo Please install Node.js from: https://nodejs.org
    pause
    exit /b 1
)

:: =======================================
:: Check Rust
:: =======================================
echo [2/3] Check Rust...
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
        set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
    ) else (
        echo [ERROR] Rust/Cargo not found!
        echo Please install Rust from: https://rustup.rs
        pause
        exit /b 1
    )
)

:: =======================================
:: Build Frontend
:: =======================================
echo.
echo [3/3] Build frontend...

cd frontend

if not exist "node_modules" (
    echo Installing npm packages...
    call npm install
    if %errorlevel% neq 0 (
        echo [ERROR] npm install failed
        cd ..
        pause
        exit /b 1
    )
)

echo Building Vue 3 + Vite...
call npm run build
if %errorlevel% neq 0 (
    echo [ERROR] Frontend build failed
    cd ..
    pause
    exit /b 1
)

cd ..

:: =======================================
:: Verify frontend output
:: =======================================
if not exist "frontend\dist\index.html" (
    echo [ERROR] frontend/dist/index.html not found
    echo Frontend build may have failed silently.
    pause
    exit /b 1
)
echo Frontend built successfully.

:: =======================================
:: Build Backend
:: =======================================
echo.
echo Building backend (Rust release)...

cd backend

cargo build --release
if %errorlevel% neq 0 (
    echo [ERROR] Backend build failed
    cd ..
    pause
    exit /b 1
)

cd ..

:: =======================================
:: Collect output
:: =======================================
echo.
echo Collecting output files...

if not exist "dist" mkdir "dist"
if not exist "dist\config" mkdir "dist\config"

:: Copy exe
if exist "backend\target\release\quarkpcs.exe" (
    copy /y "backend\target\release\quarkpcs.exe" "dist\QuarkPCS.exe" >nul
    echo Copied quarkpcs.exe
) else if exist "backend\target\release\quarkpcs" (
    copy /y "backend\target\release\quarkpcs" "dist\QuarkPCS" >nul
    echo Copied quarkpcs
) else (
    echo [ERROR] Binary not found in target/release/
    pause
    exit /b 1
)

:: Copy config example
if exist "backend\config\app.toml.example" (
    copy /y "backend\config\app.toml.example" "dist\config\app.toml.example" >nul
)

:: =======================================
:: Done
:: =======================================
echo.
echo ================================================
echo   Build successful!
echo.
echo   Output: dist\QuarkPCS.exe
echo   Launch: Double-click QuarkPCS.exe
echo   Web UI: http://localhost:18888
echo ================================================
echo.

echo First run will auto-create config/app.toml
echo Set your Quark cookie via Web UI Settings page.

pause
