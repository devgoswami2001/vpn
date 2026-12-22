$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot\.."
cargo build --locked --release -p vipee-client -p vipee
if ($LASTEXITCODE) {throw 'Build failed'}
if (!(Test-Path target/wintun.zip)) {
 Invoke-WebRequest -UseBasicParsing https://www.wintun.net/builds/wintun-0.14.1.zip -OutFile target/wintun.zip
}
if ((Get-FileHash target/wintun.zip).Hash -ne '07C256185D6EE3652E09FA55C0B673E2624B565E02C4B9091C79CA7D2F24EF51') {throw 'Archive mismatch'}
Expand-Archive target/wintun.zip target/vendor -Force
if ((Get-AuthenticodeSignature target/vendor/wintun/bin/amd64/wintun.dll).Status -ne 'Valid') {throw 'DLL signature invalid'}
rustc --edition 2021 installer/setup.rs -O -o target/release/VipeeVPN-Setup.exe
if ($LASTEXITCODE) {throw 'Installer build failed'}
