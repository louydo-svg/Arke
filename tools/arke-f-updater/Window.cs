using System;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace ArkeF {
class Window : Form {
    readonly Engine engine;
    readonly Label local, remote, status;
    readonly Button check, start, restore;
    readonly ProgressBar bar;
    readonly TextBox log;
    Engine.Package package;
    bool busy;
    static readonly Color Ink = Color.FromArgb(37,47,63);
    static readonly Color Accent = Color.FromArgb(181,65,23);
    T Add<T>(T c,int x,int y,int width,int height) where T:Control {
        c.SetBounds(x,y,width,height); Controls.Add(c); return c;
    }
    Label Line(string s,int x,int y,int w,int size) {
        return Add(new Label { Text=s, Font=new Font(Font.FontFamily,size,FontStyle.Bold),
            TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true },x,y,w,36);
    }
    Button ActionButton(string name,int x,Color background, Color foreground) {
        var b=Add(new Button { Text=name, FlatStyle=FlatStyle.Flat, BackColor=background,
                ForeColor=foreground,Cursor=Cursors.Hand },x,330,145,40);
        b.FlatAppearance.BorderSize=0;
        return b;
    }
    Window(string file) {
        engine=Engine.ForDesktop(Report);
        Font=new Font("Microsoft JhengHei UI",10);
        AutoScaleDimensions=new SizeF(96,96);
        AutoScaleMode=AutoScaleMode.Dpi;
        ClientSize=new Size(540,394);
        Text="Arke-F 本機更新工具";
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        BackColor=Color.White; ForeColor=Ink;
        StartPosition=FormStartPosition.CenterScreen;
        FormBorderStyle=FormBorderStyle.FixedSingle; MaximizeBox=false;
        Line("Arke-F   本機更新",26,18,480,17).ForeColor=Accent;
        local=Line("",26,65,230,12);
        remote=Line("",278,65,235,12);
        Add(new Label {Text="將已下載的 Arke-F 主程式或 ZIP 拖到這裡，亦可按「選擇新版」。\r\n只更新同一資料夾的 Arke-F.exe，保留本機書籤與設定。"},28,113,495,48);
        status=Line("請選擇來源可信的 Arke-F 更新檔。",26,162,487,10);
        bar=Add(new ProgressBar(),28,204,484,6);
        log=Add(new TextBox {ReadOnly=true,Multiline=true,ScrollBars=ScrollBars.Vertical,
            BorderStyle=BorderStyle.None,BackColor=Color.FromArgb(245,246,248),ForeColor=Ink,TabStop=false},28,225,484,86);
        check=ActionButton("選擇新版",28,Ink,Color.White);
        start=ActionButton("開始更新",197,Accent,Color.White);
        restore=ActionButton("還原舊版",367,Color.FromArgb(232,236,240),Ink);
        check.Click+=delegate {
            using (var picker=new OpenFileDialog {Title="選擇下載好的 Arke-F", Filter="Arke-F 主程式或壓縮檔|*.exe;*.zip",RestoreDirectory=true}) {
                if(picker.ShowDialog(this)==DialogResult.OK) Inspect(picker.FileName);
            }
        };
        AllowDrop=true;
        DragEnter+=delegate(object s,DragEventArgs e) {
            if(!busy && e.Data.GetDataPresent(DataFormats.FileDrop)) e.Effect=DragDropEffects.Copy;
        };
        DragDrop+=delegate(object s,DragEventArgs e) {
            var files=e.Data.GetData(DataFormats.FileDrop) as string[];
            if(!busy && files!=null && files.Length==1) Inspect(files[0]);
        };
        start.Click+=delegate {
            var selected=package;
            if(selected==null || busy) return;
            Work("準備更新",delegate {engine.Install(selected);},
                delegate {package=null;return "更新完成，可以重新開啟 Arke-F。";});
        };
        restore.Click+=delegate {
            if (MessageBox.Show(this,"要將主程式還原為 "+engine.Backup+" 嗎？書籤和設定會保留。",Text,
                MessageBoxButtons.OKCancel,MessageBoxIcon.Question)==DialogResult.OK)
                Work("正在還原",engine.Restore,delegate {package=null;return "已還原舊版。";});
        };
        FormClosing+=delegate(object sender,FormClosingEventArgs e) {
            if (busy && e.CloseReason==CloseReason.UserClosing) {
                e.Cancel=true; MessageBox.Show(this,"請等目前的工作結束再關閉。");
            }
        };
        RefreshState();
        Shown+=delegate {
            if(engine.Current==null) return;
            if(file!=null) {Inspect(file);return;}
            try {
                var found=Directory.EnumerateFiles(AppDomain.CurrentDomain.BaseDirectory,"Arke-F-*")
                    .Where(f=>f.EndsWith(".zip",StringComparison.OrdinalIgnoreCase) ||
                        (f.EndsWith(".exe",StringComparison.OrdinalIgnoreCase) && Char.IsDigit(Path.GetFileName(f)[7])))
                    .Take(2).ToArray();
                if(found.Length==1) Inspect(found[0]);
            } catch(IOException e){log.Text=e.Message;}
              catch(UnauthorizedAccessException e){log.Text=e.Message;}
        };
    }
    void Inspect(string path) {
        if(busy) return;
        package=null;
        Work("檢查更新檔",delegate {package=engine.Inspect(path);},delegate {
            log.Text=package.Path+"\r\nSHA-256  "+package.Digest;
            return "確認檔案來源後，請關閉 Arke-F，再按「開始更新」。";
        });
    }
    void RefreshState() {
        var v=engine.Current;
        local.Text="目前版本　"+(v==null?"未找到":v.ToString());
        remote.Text="新版檔案　"+(package==null?"尚未選擇":package.Version.ToString());
        check.Enabled=!busy && v!=null;
        start.Enabled=check.Enabled && package!=null && package.Version>v;
        start.BackColor=start.Enabled?Accent:Color.FromArgb(232,236,240);
        var old=engine.Backup;
        restore.Enabled=check.Enabled && old!=null && old<v;
        restore.Text=restore.Enabled?"還原 "+old:"還原舊版";
        if (v==null) status.Text="請將更新工具和 Arke-F.exe 放在一起。";
        bar.Style=busy?ProgressBarStyle.Marquee:ProgressBarStyle.Blocks;
    }
    void Report(string message) {
        BeginInvoke(new Action(delegate { if(busy) log.AppendText(message+"\r\n"); }));
    }
    async void Work(string title,Action action,Func<string> result) {
        if(busy) return;
        busy=true; RefreshState(); status.Text=title; log.Clear(); bar.Value=0;
        try {
            await Task.Run(action);
            status.Text=result(); bar.Value=100;
        } catch(Exception ex) {
            status.Text="操作未完成，請查看下方說明。";
            log.AppendText(ex.Message+"\r\n");
        } finally {busy=false; RefreshState();}
    }
    [STAThread] static void Main(string[] args) {
        bool first;
        using (var guard=new Mutex(true,@"Local\Arke-F-Updater-1",out first)) {
            if(!first) {MessageBox.Show("更新工具已經開啟。"); return;}
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new Window(args.Length==1?args[0]:null));
        }
    }
}
}
