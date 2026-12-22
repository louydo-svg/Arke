using System;
using System.Drawing;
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
    Version latest;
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
    Window() {
        engine=Engine.ForDesktop(Report);
        Font=new Font("Microsoft JhengHei UI",10);
        AutoScaleDimensions=new SizeF(96,96);
        AutoScaleMode=AutoScaleMode.Dpi;
        ClientSize=new Size(540,394);
        Text="Arke-F 更新工具";
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        BackColor=Color.White; ForeColor=Ink;
        StartPosition=FormStartPosition.CenterScreen;
        FormBorderStyle=FormBorderStyle.FixedSingle; MaximizeBox=false;
        Line("Arke-F   更新工具",26,18,480,17).ForeColor=Accent;
        local=Line("",26,65,230,12);
        remote=Line("官方版本　尚未檢查",278,65,235,12);
        Add(new Label {Text="只更新同一資料夾的 Arke-F.exe。書籤和設定留在本機。\r\n更新需要 Git、Rust 及 C++ 編譯工具，日常使用不需要。"},28,113,495,48);
        status=Line("",26,162,487,10);
        bar=Add(new ProgressBar(),28,204,484,6);
        log=Add(new TextBox {ReadOnly=true, Multiline=true, ScrollBars=ScrollBars.Vertical,
            BorderStyle=BorderStyle.None,BackColor=Color.FromArgb(245,246,248),ForeColor=Ink},28,225,484,86);
        check=ActionButton("檢查更新",28,Ink,Color.White);
        start=ActionButton("開始更新",197,Accent,Color.White);
        restore=ActionButton("還原舊版",367,Color.FromArgb(232,236,240),Ink);
        check.Click+=delegate {
            latest=null;
            Work("正在查詢官方正式版",delegate { latest=engine.Latest(); },
                delegate { return latest > engine.Current ? "有可用的新版，請關閉 Arke-F 後按「開始更新」。" : "目前已是最新版本。"; });
        };
        start.Click+=delegate {
            if (MessageBox.Show(this,"將下載官方 "+latest+" 原始碼，套用最愛列並重新編譯。\r\n請預留約 25 GB 空間，過程可能需要數十分鐘。繼續嗎？",
                Text,MessageBoxButtons.OKCancel,MessageBoxIcon.Information)==DialogResult.OK)
                Work("準備更新",delegate {engine.Update(latest);},delegate {
                    return engine.CleanupWarning==null?"更新完成，可以重新開啟 Arke-F。":"更新完成，部分暫存檔案未清除，請見下方。";
                });
        };
        restore.Click+=delegate {
            if (MessageBox.Show(this,"要將主程式還原為 "+engine.Backup+" 嗎？書籤和設定會保留。",Text,
                MessageBoxButtons.OKCancel,MessageBoxIcon.Question)==DialogResult.OK)
                Work("正在還原",engine.Restore,delegate { return "已還原舊版。"; });
        };
        FormClosing+=delegate(object sender,FormClosingEventArgs e) {
            if (busy && e.CloseReason==CloseReason.UserClosing) {
                e.Cancel=true; MessageBox.Show(this,"請等目前的工作結束再關閉。");
            }
        };
        status.Text="按「檢查更新」查詢正式版。";
        RefreshState();
    }
    void RefreshState() {
        var v=engine.Current;
        local.Text="目前版本　"+(v==null?"未找到":v.ToString());
        remote.Text="官方版本　"+(latest==null?"尚未檢查":latest.ToString());
        check.Enabled=!busy && v!=null;
        start.Enabled=check.Enabled && latest!=null && latest>v;
        start.BackColor=start.Enabled?Accent:Color.FromArgb(232,236,240);
        var old=engine.Backup;
        restore.Enabled=check.Enabled && old!=null && old<v;
        restore.Text=restore.Enabled?"還原 "+old:"還原舊版";
        if (v==null) status.Text="請將更新工具和 Arke-F.exe 放在一起。";
        bar.Style=busy?ProgressBarStyle.Marquee:ProgressBarStyle.Blocks;
    }
    void Report(string message) {
        BeginInvoke(new Action(delegate {
            if (!message.StartsWith("正在編譯　")) status.Text=message;
            log.AppendText(message+"\r\n");
        }));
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
    [STAThread] static void Main() {
        bool first;
        using (var guard=new Mutex(true,@"Local\Arke-F-Updater-1",out first)) {
            if(!first) {MessageBox.Show("更新工具已經開啟。"); return;}
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new Window());
        }
    }
}
}
