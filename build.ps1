# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

param([switch]$Full)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$file = 'frp_0.72.1_windows_amd64'
$hash = 'a84999c49c57a6a984b294b569b4432529a526d3772e213da21eb8a2802f4e25'
$frpcHash = '2963409d1b4cdc60b00b36993fae695b2de2c5bebeafec6fdafc7b2c57094583'
if ($Full) {
    if (!(Test-Path release.zip)) { throw 'Full build requires release.zip (official frp_0.72.1_windows_amd64.zip).' }
    if ((Get-FileHash release.zip).Hash -ne $hash) { throw 'Invalid release.zip SHA256' }
    Expand-Archive release.zip -DestinationPath vendor -Force
    Copy-Item "vendor/$file/frpc.exe" frpc.exe -Force
    Copy-Item "vendor/$file/LICENSE" LICENSE-frp.txt -Force
}
if (!(Test-Path frpc.exe)) { throw 'Missing frpc.exe' }
if ((Get-FileHash frpc.exe -Algorithm SHA256).Hash -ne $frpcHash) { throw 'Invalid frpc.exe SHA256' }
if (!(Test-Path LICENSE-frp.txt)) { throw 'Missing LICENSE-frp.txt' }
New-Item package -ItemType Directory -Force | Out-Null
Copy-Item README.md,LICENSE,NOTICE,LICENSE-frp.txt package/ -Force
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /optimize+ /codepage:65001 /target:winexe /win32icon:FrpTray.ico /resource:FrpTray.ico /out:package/FrpTray.exe /r:System.Security.dll /r:System.Runtime.Serialization.dll FrpTray.cs
if ($LASTEXITCODE) { throw 'Compile failed' }
try { Copy-Item package/FrpTray.exe . -Force }
catch { Write-Warning 'FrpTray.exe 正在运行，已跳过更新根目录副本；退出程序后重新运行构建。' }
Copy-Item frpc.exe package/ -Force
Compress-Archive package/FrpTray.exe,package/LICENSE,package/NOTICE,package/README.md FrpTray-manager-only.zip -Force
Compress-Archive package/FrpTray.exe,package/frpc.exe,package/LICENSE,package/LICENSE-frp.txt,package/NOTICE,package/README.md FrpTray-win-x64.zip -Force
