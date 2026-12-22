param([ValidateSet('Pin','Up','Down')]$Mode,$First,$Second,$Third)
$ErrorActionPreference='Stop'
$group='VipeeVPN-7b262c53'
$journal=Join-Path $PSScriptRoot 'gateway.json'
if ($Mode -eq 'Down') {
 if (Test-Path $journal) {
  $r=Get-Content $journal -Raw | ConvertFrom-Json
  Get-NetRoute -DestinationPrefix $r.prefix -InterfaceIndex $r.index -NextHop $r.hop -PolicyStore ActiveStore -ErrorAction SilentlyContinue | Remove-NetRoute -Confirm:$false
  Remove-Item -LiteralPath $journal
 }
 Get-NetFirewallRule -Group $group -ErrorAction SilentlyContinue | Remove-NetFirewallRule
 return
}
if ($Mode -eq 'Up') {
 $idx=[int]$First
 if ((Get-NetAdapter -InterfaceIndex $idx).Name -ne 'VipeeVPN') {throw 'Unexpected interface'}
 Set-NetIPInterface -InterfaceIndex $idx -AddressFamily IPv4 -NlMtuBytes ([int]$Third) -InterfaceMetric 1 -PolicyStore ActiveStore
 New-NetIPAddress -InterfaceIndex $idx -IPAddress $Second -PrefixLength 24 -PolicyStore ActiveStore
 Set-DnsClientServerAddress -InterfaceIndex $idx -ServerAddresses '1.1.1.1','1.0.0.1'
 foreach ($prefix in '0.0.0.0/1','128.0.0.0/1') {
  New-NetRoute -InterfaceIndex $idx -DestinationPrefix $prefix -NextHop 0.0.0.0 -RouteMetric 1 -PolicyStore ActiveStore
 }
 return
}
if (Test-Path $journal) {throw 'Recover previous connection first'}
$gw=[ipaddress]$First
$route=Get-NetRoute -DestinationPrefix '0.0.0.0/0' | Sort-Object -Property @{Expression={$_.RouteMetric+$_.InterfaceMetric}} | Select-Object -First 1
if (!$route -or (Get-NetRoute -DestinationPrefix "$First/32" -ErrorAction SilentlyContinue)) {throw 'Cannot pin gateway'}
@{prefix="$First/32";index=$route.InterfaceIndex;hop=$route.NextHop} | ConvertTo-Json | Set-Content $journal
New-NetRoute -DestinationPrefix "$First/32" -InterfaceIndex $route.InterfaceIndex -NextHop $route.NextHop -PolicyStore ActiveStore
if (Get-NetFirewallProfile -PolicyStore ActiveStore | Where-Object Enabled -ne True) {throw 'Firewall required'}
function Add-VipeeBlock($Label,$Options) {
 New-NetFirewallRule -Name "$group-$Label" -DisplayName "VipeeVPN $Label" -Group $group -Profile Any -Direction Outbound -Action Block @Options
}
Add-VipeeBlock IPv6 @{RemoteAddress='::/0'}
$interfaces=@(Get-NetAdapter | Where-Object Name -ne 'VipeeVPN' | Select-Object -ExpandProperty Name)
foreach ($proto in 'UDP','TCP') {
 Add-VipeeBlock "DNS-$proto" @{InterfaceAlias=$interfaces;Protocol=$proto;RemotePort=53,853}
}
if ($Second -eq '1') {
 $bytes=$gw.GetAddressBytes()
 [array]::Reverse($bytes)
 $n=[BitConverter]::ToUInt32($bytes,0)
 function ConvertTo-VipeeAddress([uint32]$Number) {
  $v=[BitConverter]::GetBytes($Number)
  [array]::Reverse($v)
  return ($v -join '.')
 }
 $ranges=@("0.0.0.0-$(ConvertTo-VipeeAddress ($n-1))","$(ConvertTo-VipeeAddress ($n+1))-255.255.255.255")
 Add-VipeeBlock Escape @{InterfaceAlias=$interfaces;RemoteAddress=$ranges}
 Add-VipeeBlock GatewayTCP @{RemoteAddress=$First;Protocol='TCP'}
 Add-VipeeBlock GatewayUDP @{RemoteAddress=$First;Protocol='UDP';RemotePort='1-442','444-65535'}
}
