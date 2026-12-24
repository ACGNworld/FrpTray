# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$tmp=New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid()))
$asm=[Reflection.Assembly]::LoadFile("$pwd\package\FrpTray.exe")
$form=$asm.CreateInstance('TrayForm',$false,[Reflection.BindingFlags]'Instance,Public',$null,@($false),$null,$null)
$flags=[Reflection.BindingFlags]'NonPublic,Instance'
function field($name){$form.GetType().GetField($name,$flags)}
function invokeForm($name){$form.GetType().GetMethod($name,$flags).Invoke($form,$null)}
function expect($pattern){
    $until=[datetime]::Now.AddSeconds(8)
    do {
        [Windows.Forms.Application]::DoEvents()
        if ((field state).GetValue($form).Text -match $pattern) {return}
        Start-Sleep -Milliseconds 30
    } while ([datetime]::Now -lt $until)
    throw (field log).GetValue($form).Text
}
[System.Windows.Forms.Application]::EnableVisualStyles()
$ls=1..5 | ForEach-Object {
    $l=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
    $l.Start()
    $l
}
try {
    $null=$form.Handle
    $previousContext=[Threading.SynchronizationContext]::Current
    [Threading.SynchronizationContext]::SetSynchronizationContext([Windows.Forms.WindowsFormsSynchronizationContext]::new())
    (field dir).SetValue($form,$tmp.FullName)
    $port,$src,$dst,$src2,$dst2=$ls.LocalEndpoint.Port
    $ls[4].Stop()
    $ls[0].Stop()
    $ls[2].Stop()
    $toml=@"
bindAddr = "127.0.0.1"
bindPort = $port
proxyBindAddr = "127.0.0.1"
auth.token = "local-test"
"@
    [IO.File]::WriteAllText("$tmp\server.toml",$toml)
    $daemon=Start-Process .\vendor\frp_0.72.1_windows_amd64\frps.exe -ArgumentList "-c `"$tmp\server.toml`"" -WindowStyle Hidden -PassThru
    (field server).GetValue($form).Text='127.0.0.1'
    $table=(field table).GetValue($form)
    $table.Rows.Clear()
    $null=$table.Rows.Add($true,'test','127.0.0.1',$src,$dst)
    $null=$table.Rows.Add($true,'second','127.0.0.1',$src2,$dst2)
    $null=$table.Rows.Add($false,'disabled','127.0.0.1',$src,$dst)
    (field control).GetValue($form).Text=$port
    (field token).GetValue($form).Text='local-test'
    (field login).GetValue($form).Checked=$false
    (field saved).GetValue($form).Login=$false
    (field retry).GetValue($form).Checked=$true
    invokeForm Start
    expect '已连接 2/2'
    if(Select-String -Path "$tmp\frpc.toml" -Pattern 'disabled'){throw 'disabled mapping'}
    $codec=(field codec).GetValue($form)
    $stream=[IO.File]::OpenRead("$tmp\settings.json")
    try{$config=$codec.ReadObject($stream)}finally{$stream.Dispose()}
    if($config.Rules.Count -ne 3 -or $config.Rules[1].Target -ne $dst2 -or $config.Rules[2].Enabled){throw 'roundtrip'}
    $config.Rules[2].Enabled=$true
    $rejected=$false
    try{$config.Validate()}catch{$rejected=$true}
    if(!$rejected){throw 'duplicate remote port'}
    if(Select-String -Path "$tmp\settings.json","$tmp\frpc.toml" -Pattern 'local-test'){throw 'plaintext'}
    foreach($idx in 1,3){
    $ls[$idx].AcceptTcpClient().Dispose()
    $client=[Net.Sockets.TcpClient]::new('127.0.0.1',$(if($idx -eq 1){$dst}else{$dst2}))
    $client.GetStream().WriteByte(42)
    $peer=$ls[$idx].AcceptTcpClientAsync()
    if(!$peer.Wait(3000)){throw 'forward timeout'}
    $peer.Result.ReceiveTimeout=3000
    if($peer.Result.GetStream().ReadByte() -ne 42){throw 'payload'}
    $peer.Result.Dispose()
    $client.Dispose()
    }
    $table.Rows.RemoveAt(2)
    $table.Rows[1].Cells[1].Value='renamed'
    $old=(field child).GetValue($form).Id
    invokeForm Restart
    expect '已连接 2/2'
    if(!(Select-String -Path "$tmp\frpc.toml" -Pattern 'renamed')){throw 'edit'}
    if((field saved).GetValue($form).Rules.Count -ne 2){throw 'delete'}
    if((field child).GetValue($form).Id -eq $old){throw 'restart'}
    (field child).GetValue($form).Kill()
    expect '重试'
    if(!(field timer).GetValue($form).Enabled){throw 'retry missing'}
    invokeForm Stop
    $ls[1].Stop()
    invokeForm Start
    expect '已连接 1/2'
    invokeForm Stop
    $ls[3].Stop()
    invokeForm Start
    expect '重试'
    invokeForm Stop
    if((field timer).GetValue($form).Enabled){throw 'timer'}
    $table.Rows.Clear()
    invokeForm Start
    expect '没有启用'
    if((field child).GetValue($form)){throw 'empty rules launched frpc'}
    'PASS: two tunnels, edit/delete, persistence, disabled, duplicate, partial, empty, token and retry'
} finally {
    [Threading.SynchronizationContext]::SetSynchronizationContext($previousContext)
    invokeForm Stop
    (field tray).GetValue($form).Dispose()
    $form.Dispose()
    if($daemon -and !$daemon.HasExited){$daemon.Kill()}
    $ls | ForEach-Object {$_.Stop()}
    Remove-Item $tmp.FullName -Recurse -Force
}
