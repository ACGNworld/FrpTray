# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
# Use a separate host: the job must never include the user's shell or running tray.
$hostCode=@'
$ErrorActionPreference='Stop'
$asm=[Reflection.Assembly]::LoadFile("$pwd\package\FrpTray.exe")
$flags=[Reflection.BindingFlags]'Static,NonPublic'
$job=$asm.GetType('TrayForm').GetMethod('CreateChildJob',$flags).Invoke($null,$null)
$p=[Diagnostics.Process]::new()
$p.StartInfo=[Diagnostics.ProcessStartInfo]@{FileName="$pwd\package\frpc.exe";Arguments='-c job-test.toml';UseShellExecute=$false;CreateNoWindow=$true;RedirectStandardOutput=$true;RedirectStandardError=$true;WorkingDirectory=$env:JOB_TEST_DIR}
$asm.GetType('TrayForm').GetMethod('StartProtected',$flags).Invoke($null,@($p,$job))
[Console]::WriteLine("$PID $($p.Id)")
$p.WaitForExit()
'@
$tmp=New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid()))
$info=[Diagnostics.ProcessStartInfo]::new("$PSHOME\pwsh.exe",'-NoProfile -EncodedCommand '+[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($hostCode)))
$info.UseShellExecute=$false
$info.RedirectStandardOutput=$true
$info.EnvironmentVariables['JOB_TEST_DIR']=$tmp.FullName
$parent=$child=$null
try {
    [IO.File]::WriteAllText("$tmp\job-test.toml", "serverAddr = `"127.0.0.1`"`nserverPort = 1`nloginFailExit = false`n")
    $parent=[Diagnostics.Process]::Start($info)
    $line=$parent.StandardOutput.ReadLineAsync()
    if(!$line.Wait(8000) -or !$line.Result){throw 'Test host startup failed'}
    $hostId,$childId=$line.Result.Split(' ')
    $child=[Diagnostics.Process]::GetProcessById([int]$childId)
    if($parent.Id -ne $hostId){throw "Launcher $($parent.Id) does not match host $hostId"}
    if($child.WaitForExit(500)){throw 'frpc exited before test'}
    $parent.Kill()
    if(!$parent.WaitForExit(3000)){throw 'host still alive'}
    if(!$child.WaitForExit(5000)){throw 'Orphan frpc'}
    'PASS: Windows terminated test frpc after parent-only kill'
} finally {
    foreach($p in $parent,$child){if($p -and !$p.HasExited){$p.Kill()}}
    Remove-Item $tmp.FullName -Recurse -Force
}
