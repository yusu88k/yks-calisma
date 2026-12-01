@echo off
rem Android APK (arm64, optimize, debug anahtariyla imzali). Cikti: proje kokunde YKS-Calisma.apk
rem Windows Gelistirici Modu kapali: Tauri'nin sembolik baglanti adimi calismaz. Rust'i Tauri derler (son adimda
rem hata verir, normal), .so'yu kopyalariz, Gradle'i Rust adimini atlayarak calistiririz, sonra imzalariz.
setlocal
set "ANDROID_HOME=%LOCALAPPDATA%\Android\Sdk"
set "NDK_HOME=%ANDROID_HOME%\ndk\27.3.13750724"
for %%i in ("%~dp0..") do set "KOK=%%~fi"
call "%~dp0vs.cmd" npx tauri android build --apk --target aarch64
set "SO=%KOK%\target\aarch64-linux-android\release\libyks_app_lib.so"
if not exist "%SO%" ( echo .so bulunamadi & exit /b 1 )
set "JNI=%KOK%\src-tauri\gen\android\app\src\main\jniLibs\arm64-v8a"
if not exist "%JNI%" mkdir "%JNI%"
del /q "%JNI%\libyks_app_lib.so" 2>nul
copy /y "%SO%" "%JNI%\libyks_app_lib.so" >nul
pushd "%KOK%\src-tauri\gen\android"
call .\gradlew.bat assembleArm64Release -x rustBuildArm64Release
if errorlevel 1 ( popd & exit /b 1 )
popd
set "HAM=%KOK%\src-tauri\gen\android\app\build\outputs\apk\arm64\release\app-arm64-release-unsigned.apk"
set "BT=%ANDROID_HOME%\build-tools\35.0.0"
call "%BT%\zipalign.bat" -f -p 4 "%HAM%" "%KOK%\YKS-Calisma-hizali.apk" 2>nul || "%BT%\zipalign.exe" -f -p 4 "%HAM%" "%KOK%\YKS-Calisma-hizali.apk"
call "%BT%\apksigner.bat" sign --ks "%USERPROFILE%\.android\debug.keystore" --ks-pass pass:android --key-pass pass:android --ks-key-alias androiddebugkey --out "%KOK%\YKS-Calisma.apk" "%KOK%\YKS-Calisma-hizali.apk"
del /q "%KOK%\YKS-Calisma-hizali.apk" 2>nul
echo APK: %KOK%\YKS-Calisma.apk
