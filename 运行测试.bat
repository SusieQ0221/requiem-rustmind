@echo off
setlocal
cd /d "%~dp0"
set "CARGO=%USERPROFILE%\.cargo\bin\cargo.exe"
set "LLVM_MINGW_BIN="
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VSDEVCMD="

for /d %%p in ("%LOCALAPPDATA%\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW.UCRT*") do (
  for /d %%q in ("%%~fp\llvm-mingw-*-ucrt-x86_64\bin") do set "LLVM_MINGW_BIN=%%~fq"
)

if not defined LLVM_MINGW_BIN (
  set "LLVM_MINGW_BIN=%LOCALAPPDATA%\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\llvm-mingw-20260616-ucrt-x86_64\bin"
)

if exist "%VSWHERE%" (
  for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find Common7\Tools\VsDevCmd.bat`) do set "VSDEVCMD=%%i"
)

if exist "%LLVM_MINGW_BIN%\x86_64-w64-mingw32-clang.exe" (
  set "PATH=%LLVM_MINGW_BIN%;%PATH%"
) else if exist "%VSDEVCMD%" (
  call "%VSDEVCMD%" -arch=x64 -host_arch=x64 >nul
)

if exist "%CARGO%" (
  "%CARGO%" fmt -- --check
  if exist "%LLVM_MINGW_BIN%\x86_64-w64-mingw32-clang.exe" (
    "%CARGO%" check --target x86_64-pc-windows-gnullvm
    "%CARGO%" test --target x86_64-pc-windows-gnullvm
  ) else (
    "%CARGO%" check
    "%CARGO%" test
  )
) else (
  cargo fmt -- --check
  cargo check
  cargo test
)
pause
endlocal
