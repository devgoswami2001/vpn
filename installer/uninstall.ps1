$ErrorActionPreference='Stop'
if ($PSScriptRoot -ne 'C:\Program Files\VipeeVPN') {throw 'Unexpected installation path'}
$service=Get-CimInstance Win32_Service -Filter "Name='VipeeVPN'"
if ($service) {
 if ($service.PathName -ne '"C:\Program Files\VipeeVPN\vipee-client.exe"') {throw 'Service mismatch'}
 Stop-Service VipeeVPN
 sc.exe delete VipeeVPN
 if ($LASTEXITCODE) {throw 'Service removal failed'}
}
& "$PSScriptRoot\network.ps1" Down
foreach ($folder in 'CommonDesktopDirectory','CommonPrograms') {
 $link=Join-Path ([Environment]::GetFolderPath($folder)) 'VipeeVPN.lnk'
 if (Test-Path -LiteralPath $link) {Remove-Item -LiteralPath $link}
}
foreach ($name in 'vipee.exe','vipee-client.exe','wintun.dll','client.toml','network.ps1','setup.ps1','LICENSE.txt','status','uninstall.ps1'){
 $file=Join-Path $PSScriptRoot $name
 if (Test-Path -LiteralPath $file) {Remove-Item -LiteralPath $file}
}
Write-Output 'Credentials retained in the restricted folder. Archive or remove them manually.'
