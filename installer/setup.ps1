$ErrorActionPreference='Stop'
if (Get-Service VipeeVPN -ErrorAction SilentlyContinue) {throw 'Service already exists'}
icacls.exe $PSScriptRoot /inheritance:r /grant:r '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-544:(OI)(CI)F'
if ($LASTEXITCODE) {throw 'ACL failed'}
New-Service -Name VipeeVPN -StartupType Manual -BinaryPathName ('"'+$PSScriptRoot+'\vipee-client.exe"')
$shell=New-Object -ComObject WScript.Shell
foreach ($folder in 'CommonDesktopDirectory','CommonPrograms') {
 $link=$shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath($folder)) 'VipeeVPN.lnk'))
 $link.TargetPath="$PSScriptRoot\vipee.exe"
 $link.WorkingDirectory=$PSScriptRoot
 $link.Save()
}
