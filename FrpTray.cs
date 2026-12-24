// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.Serialization;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Runtime.Serialization.Json;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Win32;
using Microsoft.Win32.SafeHandles;

public class Mapping {
    public string Local="127.0.0.1", Name="example";
    public int Source=8080, Target=8080;
    public bool Enabled=true;
    public string Toml(){
        return "[[proxies]]\nname = \""+Name+"\"\ntype = \"tcp\"\nlocalIP = \""+Local+"\"\nlocalPort = "+Source+"\nremotePort = "+Target+"\n";
    }
}

[DataContract]
public class Config {
    [DataMember] public string Server="", Secret="";
    [DataMember] public int Control=7000;
    [DataMember] public List<Mapping> Rules=new List<Mapping>{new Mapping()};
    [DataMember(EmitDefaultValue=false)] string Local,Name;
    [DataMember(EmitDefaultValue=false)] int Source,Target;
    [OnDeserialized] void Migrate(StreamingContext context){
        if(Rules==null)Rules=new List<Mapping>{new Mapping{Local=Local,Name=Name,Source=Source,Target=Target}};
        Local=Name=null; Source=Target=0;
    }
    [DataMember]
    public bool Login, Connect, Retry=true;

    public string Password {
        get { return string.IsNullOrEmpty(Secret) ? "" : Encoding.UTF8.GetString(ProtectedData.Unprotect(Convert.FromBase64String(Secret),null,DataProtectionScope.CurrentUser)); }
    }
    public void Protect(string text) {
        Secret = text.Length==0 ? "" : Convert.ToBase64String(ProtectedData.Protect(Encoding.UTF8.GetBytes(text),null,DataProtectionScope.CurrentUser));
    }
    public void Validate() {
        if (Uri.CheckHostName(Server)==UriHostNameType.Unknown)
            throw new Exception("请填写 IP 或主机名，不含协议和端口。");
        if(Control<1 || Control>65535)throw new Exception("服务器端口范围：1–65535。");
        var names=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var ports=new HashSet<int>{Control};
        int i=0;
        foreach(var r in Rules){
            string prefix="第 "+(++i)+" 行：";
            if(!Regex.IsMatch(r.Name??"",@"\A[a-zA-Z0-9_.-]{1,64}\z"))throw new Exception(prefix+"名称限 1–64 位英文字母、数字、点、横线或下划线。");
            if(!names.Add(r.Name))throw new Exception(prefix+"映射名称重复。");
            if(Uri.CheckHostName(r.Local)==UriHostNameType.Unknown)throw new Exception(prefix+"本地地址无效。");
            if(r.Source<1 || r.Source>65535 || r.Target<1 || r.Target>65535)throw new Exception(prefix+"端口范围：1–65535。");
            if(r.Enabled && !ports.Add(r.Target))throw new Exception(prefix+"远程端口与其他启用的映射或服务器端口冲突。");
        }
    }
    public string Toml(IEnumerable<Mapping> active) {
        Validate();
        return "serverAddr = \""+Server+"\"\nserverPort = "+Control+"\nloginFailExit = true\nlog.disablePrintColor = true\n"+
            (string.IsNullOrEmpty(Secret)?"":"auth.method = \"token\"\nauth.token = \"{{ .Envs.FRPTRAY_TOKEN }}\"\n")+
            string.Concat(active.Select(r=>r.Toml()));
    }
}

class TrayForm : Form {
    const uint JobObjectExtendedLimitInformation=9, JobObjectLimitKillOnJobClose=0x2000;
    [StructLayout(LayoutKind.Sequential)] struct IoCounters { public ulong ReadOperationCount,WriteOperationCount,OtherOperationCount,ReadTransferCount,WriteTransferCount,OtherTransferCount; }
    [StructLayout(LayoutKind.Sequential)] struct JobLimits {
        public long PerProcessUserTimeLimit,PerJobUserTimeLimit;
        public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize,MaximumWorkingSetSize;
        public uint ActiveProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass,SchedulingClass;
        public IoCounters IoInfo;
        public UIntPtr ProcessMemoryLimit,JobMemoryLimit,PeakProcessMemoryUsed,PeakJobMemoryUsed;
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] static extern IntPtr CreateJobObject(IntPtr attributes,string name);
    [DllImport("kernel32.dll",SetLastError=true)] static extern bool SetInformationJobObject(IntPtr job,uint infoClass,ref JobLimits info,uint length);
    [DllImport("kernel32.dll",SetLastError=true)] static extern bool CloseHandle(IntPtr handle);
    static SafeFileHandle CreateChildJob(){
        var job=CreateJobObject(IntPtr.Zero,null);
        if(job==IntPtr.Zero)throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        var limits=new JobLimits{LimitFlags=JobObjectLimitKillOnJobClose};
        if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,ref limits,(uint)Marshal.SizeOf(typeof(JobLimits)))){
            int error=Marshal.GetLastWin32Error();
            CloseHandle(job);
            throw new System.ComponentModel.Win32Exception(error);
        }
        return new SafeFileHandle(job,true);
    }
    [DllImport("kernel32.dll",SetLastError=true)] static extern bool AssignProcessToJobObject(SafeFileHandle job,IntPtr process);
    static void StartProtected(Process process,SafeFileHandle job){
        process.Start();
        try{
            if(!AssignProcessToJobObject(job,process.Handle))
                throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        }catch{
            if(!process.HasExited)process.Kill();
            throw;
        }
    }
    [STAThread] static void Main(string[] args) {
        bool first;
        using(var mutex=new System.Threading.Mutex(true,"Local\\FrpTray",out first)) {
            if(!first){MessageBox.Show("程序已运行，请双击托盘图标。");return;}
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new TrayForm(Array.IndexOf(args,"/tray")>=0));
        }
    }
    readonly string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"FrpTray");
    string Json {get{return Path.Combine(dir,"settings.json");}}
    readonly DataContractJsonSerializer codec=new DataContractJsonSerializer(typeof(Config));
    readonly NotifyIcon tray=new NotifyIcon();
    readonly TextBox server=new TextBox(),token=new TextBox(),control=new TextBox();
    readonly DataGridView table=new DataGridView{Dock=DockStyle.Fill,Height=200,RowHeadersVisible=false,AllowUserToAddRows=false,AllowUserToDeleteRows=false,MultiSelect=false,AutoSizeColumnsMode=DataGridViewAutoSizeColumnsMode.Fill,BackgroundColor=Color.White,EditMode=DataGridViewEditMode.EditOnEnter};
    readonly HashSet<string> connected=new HashSet<string>();
    int total;
    readonly CheckBox login=new CheckBox{Text="登录时启动",AutoSize=true},connect=new CheckBox{Text="启动时连接",AutoSize=true},retry=new CheckBox{Text="异常退出后重试",AutoSize=true};
    readonly TextBox log=new TextBox{Multiline=true,ReadOnly=true,ScrollBars=ScrollBars.Vertical,Dock=DockStyle.Fill};
    readonly Label state=new Label{AutoSize=true,ForeColor=Color.Teal};
    readonly Timer timer=new Timer{Interval=15000};
    readonly TableLayoutPanel grid=new TableLayoutPanel{ColumnCount=2,Dock=DockStyle.Fill,Padding=new Padding(16),AutoScroll=true};
    Config saved=new Config();
    Process child;
    SafeFileHandle childJob;
    protected override void Dispose(bool disposing){
        if(disposing && childJob!=null)childJob.Dispose();
        base.Dispose(disposing);
    }
    int generation;
    bool wanted,closing;

    public TrayForm(bool hidden) {
        Text="FrpTray  ·  TCP"; Font=new Font("Microsoft YaHei UI",10);
        ClientSize=new Size(730,660); MinimumSize=new Size(640,600); StartPosition=FormStartPosition.CenterScreen;
        grid.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute,125));
        grid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100));
        Controls.Add(grid);
        string error=null;
        try {
            Directory.CreateDirectory(dir);
            if(File.Exists(Json)) using(var f=File.OpenRead(Json)) {
                var c=(Config)codec.ReadObject(f); c.Validate(); token.Text=c.Password; saved=c;
            }
        } catch(Exception e){error="读取配置失败，已暂停自动连接："+e.Message;}
        Row("服务器地址",server,saved.Server); Row("服务器端口",control,saved.Control);
        token.UseSystemPasswordChar=true; Row("Token（可选）",token,token.Text);
        Wide(Flow(Btn("新增映射",AddRule),Btn("删除选中行",RemoveRule),Btn("检测选中端口",Probe),new Label{Text="点击单元格修改，勾选启用",AutoSize=true,Margin=new Padding(8,9,0,0)}));
        table.Columns.Add(new DataGridViewCheckBoxColumn{Name="Enabled",HeaderText="启用",FillWeight=50});
        table.Columns.Add("Name","映射名称");table.Columns.Add("Local","本地地址");
        table.Columns.Add("Source","本地端口");table.Columns.Add("Target","远程端口");
        table.Columns[2].FillWeight=150;
        foreach(DataGridViewColumn col in table.Columns)col.SortMode=DataGridViewColumnSortMode.NotSortable;
        table.RowTemplate.Height=29;
        Wide(table);grid.RowStyles[grid.RowCount-1]=new RowStyle(SizeType.Percent,60);
        foreach(var r in saved.Rules)table.Rows.Add(r.Enabled,r.Name,r.Local,r.Source,r.Target);
        login.Checked=saved.Login; connect.Checked=saved.Connect; retry.Checked=saved.Retry;
        Wide(Flow(login,connect,retry));
        Wide(new Label{AutoSize=true,Text="映射可能允许公网访问。请启用服务鉴权，并限制远端访问来源。",ForeColor=Color.SaddleBrown});
        Wide(Flow(Btn("保存配置",SaveOnly),Btn("启动",Start),Btn("保存并重启",Restart),Btn("停止",Stop)));
        Wide(state); Wide(log); grid.RowStyles[grid.RowCount-1]=new RowStyle(SizeType.Percent,40);
        var menu=new ContextMenuStrip();
        menu.Items.Add("配置与日志",null,(a,b)=>{Show();WindowState=FormWindowState.Normal;Activate();});
        menu.Items.Add("启动",null,(a,b)=>Start()); menu.Items.Add("重启",null,(a,b)=>Restart());
        menu.Items.Add("停止",null,(a,b)=>Stop()); menu.Items.Add("退出",null,(a,b)=>{closing=true;Close();});
        Icon=new Icon(typeof(TrayForm),"FrpTray.ico");
        tray.ContextMenuStrip=menu;
        tray.Icon=new Icon(Icon,SystemInformation.SmallIconSize);
        tray.Visible=true;
        tray.DoubleClick+=(a,b)=>menu.Items[0].PerformClick();
        timer.Tick+=(a,b)=>{timer.Stop();if(wanted)Launch();};
        FormClosing+=(a,e)=>{
            if(!closing && e.CloseReason==CloseReason.UserClosing){e.Cancel=true;Hide();return;}
            closing=true; Stop(); tray.Dispose(); timer.Dispose();
        };
        Status("已停止");
        Shown+=(a,b)=>{
            if(error!=null){Write(error);return;}
            if(hidden) Hide();
            if(saved.Connect){wanted=true;Launch();}
        };
    }
    void Row(string label,TextBox field,object value){
        int i=grid.RowCount++; grid.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        grid.Controls.Add(new Label{Text=label,AutoSize=true,Anchor=AnchorStyles.Left},0,i);
        field.Text=value.ToString(); field.Dock=DockStyle.Fill; grid.Controls.Add(field,1,i);
    }
    void Wide(Control item){
        grid.RowStyles.Add(new RowStyle(SizeType.AutoSize)); grid.Controls.Add(item,0,grid.RowCount++); grid.SetColumnSpan(item,2);
    }
    FlowLayoutPanel Flow(params Control[] items){
        var p=new FlowLayoutPanel{AutoSize=true,Dock=DockStyle.Fill}; p.Controls.AddRange(items); return p;
    }
    Button Btn(string text,Action action){
        var b=new Button{Text=text,AutoSize=true}; b.Click+=(x,y)=>action(); return b;
    }
    void AddRule(){
        table.EndEdit();
        int i=table.Rows.Add(true,"","127.0.0.1","","");
        table.CurrentCell=table.Rows[i].Cells[1];table.BeginEdit(true);
    }
    void RemoveRule(){
        var row=table.CurrentRow;
        if(row!=null && MessageBox.Show(this,"删除第 "+(row.Index+1)+" 行映射？保存后生效。","删除映射",MessageBoxButtons.YesNo)==DialogResult.Yes)table.Rows.Remove(row);
    }
    string Cell(DataGridViewRow row,int i){return Convert.ToString(row.Cells[i].Value).Trim();}
    int Port(string text){
        int n;return int.TryParse(text,out n)?n:0;
    }
    bool Save(){
        try {
            if(!table.EndEdit())return false;
            var c=new Config{Server=server.Text.Trim(),Control=Port(control.Text),Login=login.Checked,Connect=connect.Checked,Retry=retry.Checked};
            c.Rules.Clear();
            foreach(DataGridViewRow row in table.Rows)c.Rules.Add(new Mapping{Enabled=Convert.ToBoolean(row.Cells[0].Value),Name=Cell(row,1),Local=Cell(row,2),Source=Port(Cell(row,3)),Target=Port(Cell(row,4))});
            c.Validate(); c.Protect(token.Text);
            using(var f=File.Create(Json+".tmp"))codec.WriteObject(f,c);
            if(c.Login || saved.Login) using(var key=Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run")) {
                if(c.Login)key.SetValue("FrpTray","\""+Application.ExecutablePath+"\" /tray");
                else key.DeleteValue("FrpTray",false);
            }
            if(File.Exists(Json)) File.Replace(Json+".tmp",Json,null); else File.Move(Json+".tmp",Json);
            saved=c;return true;
        } catch(Exception e){MessageBox.Show(e.Message,"无法保存");return false;}
    }
    void SaveOnly(){
        if(wanted && MessageBox.Show("保存会停止当前连接，是否继续？","保存配置",MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
        if(Save()){if(wanted)Stop();Write("已保存配置。点击启动以应用。");}
    }
    static async Task<bool> Reach(string host,int port){
        using(var socket=new TcpClient(host.Contains(":")?AddressFamily.InterNetworkV6:AddressFamily.InterNetwork))try{
            var t=socket.ConnectAsync(host,port); if(await Task.WhenAny(t,Task.Delay(1800))!=t)return false;
            await t;return true;
        }catch{return false;}
    }
    async void Probe(){
        try{
            table.EndEdit();var row=table.CurrentRow;
            if(row==null){Write("请先选择映射。");return;}
            string host=Cell(row,2);int n=Port(Cell(row,3));
            if(Uri.CheckHostName(host)==UriHostNameType.Unknown || n<1 || n>65535){Write("请检查本地地址和端口。");return;}
            bool ok=await Reach(host,n);
            if(!closing)Write(host+":"+n+(ok?" 可连接，请确认监听服务。":" 无法连接，请检查本地服务和端口。"));
        }catch(Exception e){if(!closing)Write(e.Message);}
    }
    void Start(){if(!wanted)Restart();else Write("已启动，修改设置后请点重启。");}
    void Restart(){if(Save()){Stop();if(child==null){wanted=true;Launch();}}}
    async void Launch(){
        int current=++generation;
        var rules=saved.Rules.Where(r=>r.Enabled).ToArray();
        total=rules.Length;connected.Clear();
        if(total==0){wanted=false;Status("没有启用的映射");return;}
        Status("检测本地端口");
        var ok=await Task.WhenAll(rules.Select(r=>Reach(r.Local,r.Source)));
        try{BeginInvoke(new Action(()=>FinishLaunch(current,rules,ok)));}catch(InvalidOperationException){}
    }
    void FinishLaunch(int current,Mapping[] rules,bool[] ok){
        if(current!=generation || closing)return;
        var active=rules.Where((r,i)=>ok[i]).ToArray();
        if(active.Length==0){Failed("本地端口不可用");return;}
        foreach(var r in rules.Except(active))Write(r.Name+" 本地端口不可用，已跳过。服务就绪后请重启映射。");
        try {
            var exe=Path.Combine(Path.GetDirectoryName(typeof(TrayForm).Assembly.Location),"frpc.exe");
            if(!File.Exists(exe)) throw new FileNotFoundException("找不到客户端："+exe+"。请完整解压 FrpTray-win-x64.zip，确保 frpc.exe 与 FrpTray.exe 位于同一目录。");
            var file=Path.Combine(dir,"frpc.toml");
            File.WriteAllText(file,saved.Toml(active),new UTF8Encoding(false));
            var info=new ProcessStartInfo(exe,"-c \""+file+"\""){
                WorkingDirectory=dir,CreateNoWindow=true,UseShellExecute=false,RedirectStandardOutput=true,RedirectStandardError=true,
                StandardOutputEncoding=Encoding.UTF8,StandardErrorEncoding=Encoding.UTF8};
            string password=saved.Password;
            info.EnvironmentVariables["FRPTRAY_TOKEN"]=password.Replace("\\","\\\\").Replace("\"","\\\"").Replace("\t","\\t");
            var p=new Process{StartInfo=info,EnableRaisingEvents=true};
            DataReceivedEventHandler line=(a,e)=>{
                if(e.Data!=null)Post(current,()=>Receive(password.Length==0?e.Data:e.Data.Replace(password,"***")));
            };
            p.OutputDataReceived+=line; p.ErrorDataReceived+=line;
            p.Exited+=(a,b)=>Post(current,()=>{child=null;p.Dispose();Failed("frpc 已退出");});
            Status("连接中");
            foreach(var r in active)Write(r.Name+"："+r.Local+":"+r.Source+" → "+saved.Server+":"+r.Target);
            if(childJob==null)childJob=CreateChildJob();
            try{StartProtected(p,childJob);}catch{p.Dispose();throw;}
            child=p; p.BeginOutputReadLine();p.BeginErrorReadLine();
        }catch(Exception e){Stop();Write(e.Message);Status("启动失败");}
    }
    void Post(int id,Action f){
        try{BeginInvoke(new Action(()=>{if(!closing && id==generation && child!=null)f();}));}catch(InvalidOperationException){}
    }
    void Receive(string line){
        Write(line);
        var match=Regex.Match(line,@"\[([\w.-]+)\] start (proxy success|error|proxy error)");
        if(match.Success){
            string name=match.Groups[1].Value;
            bool success=match.Groups[2].Value=="proxy success";
            if(success)connected.Add(name);else connected.Remove(name);
            Status("已连接 "+connected.Count+"/"+total+(success?"":" · 映射失败，请查看日志"));
        }else if(line.Contains("try to connect")||line.Contains("connection closed")||line.Contains("connect to server error")){
            connected.Clear();Status("连接中 / 重连中");
        }
    }
    void Failed(string reason){
        wanted=wanted && saved.Retry;
        Status(reason+(wanted?"，15 秒后重试":""));Write(state.Text);if(wanted)timer.Start();
    }
    void Stop(){
        wanted=false;timer.Stop();
        if(child!=null){
            try{if(!child.HasExited)child.Kill();child.WaitForExit(2000);}
            catch(Exception e){Write(e.Message);}
            if(!child.HasExited){Status("停止失败");return;}
            child.Dispose();child=null;
        }
        generation++; Status("已停止");
    }
    void Status(string text){state.Text=text;tray.Text="FrpTray · "+text;}
    void Write(string text){
        string line=DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss ")+text+Environment.NewLine;
        log.AppendText(line);if(log.TextLength>32000)log.Text=log.Text.Substring(log.TextLength-20000);
        try{
            var file=new FileInfo(Path.Combine(dir,"frpc.log"));
            if(file.Exists && file.Length>=524288){File.Delete(file.FullName+".1");File.Move(file.FullName,file.FullName+".1");}
            File.AppendAllText(Path.Combine(dir,"frpc.log"),line);
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
}
