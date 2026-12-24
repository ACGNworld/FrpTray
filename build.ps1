# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

param([switch]$Full)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$file = 'frp_0.72.1_windows_amd64'
$hash = 'a84999c49c57a6a984b294b569b4432529a526d3772e213da21eb8a2802f4e25'
New-Item package -ItemType Directory -Force | Out-Null
Copy-Item README.md,LICENSE,NOTICE package/
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /optimize+ /codepage:65001 /target:winexe /win32icon:FrpTray.ico /resource:FrpTray.ico /out:package/FrpTray.exe /r:System.Security.dll /r:System.Runtime.Serialization.dll FrpTray.cs
if ($LASTEXITCODE) { throw 'Compile failed' }
Compress-Archive package/FrpTray.exe,package/LICENSE,package/NOTICE,package/README.md FrpTray-manager-only.zip -Force
if (!$Full) { return }
if (!(Test-Path release.zip)) { Write-Warning 'Manager only. No approved frp archive available.'; return }
if ((Get-FileHash release.zip).Hash -ne $hash) { throw 'Invalid release.zip SHA256' }
Expand-Archive release.zip -DestinationPath vendor -Force
Copy-Item "vendor/$file/frpc.exe" package/
Copy-Item "vendor/$file/LICENSE" package/LICENSE-frp.txt
if (Test-Path FrpTray.exe) {
    if (!(Test-Path frpc.exe)) { Copy-Item package/frpc.exe . }
}
Compress-Archive package/FrpTray.exe,package/frpc.exe,package/LICENSE,package/LICENSE-frp.txt,package/NOTICE,package/README.md FrpTray-win-x64.zip -Force
