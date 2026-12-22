using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace ArkeF {
public sealed class Engine {
    const string Repo = "https://github.com/Koimsurai/Arke.git";
    const string BaseCommit = "06c1ea9fddf591f1c44345c741b1f3002e8a59bf";
    const string KnownRelease = "a272bf9becaae11a505f73b8811899d1f848b0ef";
    readonly string app, backup;
    readonly Action<string> report;
    static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    static readonly string Rustup = Environment.GetEnvironmentVariable("RUSTUP_HOME") ??
        Path.Combine(Environment.GetEnvironmentVariable("USERPROFILE") ??
            Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".rustup");
    public Engine(string folder, string storage, Action<string> progress) {
        app = Path.Combine(Path.GetFullPath(folder), "Arke-F.exe");
        backup = Path.Combine(storage, "Arke-F.previous.exe");
        report = progress ?? delegate {};
    }
    public static Engine ForDesktop(Action<string> progress) {
        return new Engine(AppDomain.CurrentDomain.BaseDirectory, Path.Combine(Local, "Arke-F-Updater"), progress);
    }
    public static Version ReadVersion(string path) {
        if (!File.Exists(path)) return null;
        var info = FileVersionInfo.GetVersionInfo(path);
        return new Version(info.FileMajorPart, info.FileMinorPart, info.FileBuildPart);
    }
    public Version Current { get { return ReadVersion(app); } }
    public Version Backup { get { return ReadVersion(backup); } }
    public string CleanupWarning { get; private set; }
    static string Hash(string path) {
        using (var f = File.OpenRead(path))
        using (var h = SHA256.Create()) return BitConverter.ToString(h.ComputeHash(f));
    }
    static string Git() {
        string desktop = Path.Combine(Local, "GitHubDesktop");
        var candidates = new [] { Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), @"Git\cmd\git.exe"),
            Path.Combine(Local, @"Programs\Git\cmd\git.exe") };
        var list = candidates.AsEnumerable();
        if (Directory.Exists(desktop))
            list = list.Concat(Directory.GetDirectories(desktop, "app-*").OrderByDescending(Directory.GetLastWriteTimeUtc)
                .Select(d => Path.Combine(d, @"resources\app\git\cmd\git.exe")));
        string git = list.FirstOrDefault(File.Exists);
        if (git == null) throw new Exception("找不到 Git。請在開發電腦安裝 Git for Windows 或 GitHub Desktop。");
        return git;
    }
    string Run(string dir, string exe, string args, bool build = false) {
        var start = new ProcessStartInfo(exe, args) {
            WorkingDirectory = dir, UseShellExecute = false, CreateNoWindow = true,
            RedirectStandardOutput = true, RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8, StandardErrorEncoding = Encoding.UTF8
        };
        start.EnvironmentVariables["GIT_TERMINAL_PROMPT"] = "0";
        start.EnvironmentVariables["GCM_INTERACTIVE"] = "never";
        foreach (string key in new[]{"GIT_DIR","GIT_WORK_TREE","GIT_INDEX_FILE","CARGO_TARGET_DIR","ARKE_VERSION","ARKE_COMMIT"})
            start.EnvironmentVariables.Remove(key);
        if (build) {
            start.EnvironmentVariables["PATH"] = Path.GetDirectoryName(exe) + ";" + start.EnvironmentVariables["PATH"];
            start.EnvironmentVariables["CARGO_TARGET_DIR"] = Path.Combine(dir, "target");
            start.EnvironmentVariables["CARGO_PROFILE_TEST_DEBUG"] = "0";
        }
        var output = new StringBuilder();
        using (var p = new Process { StartInfo = start }) {
            DataReceivedEventHandler collect = delegate(object sender, DataReceivedEventArgs e) {
                if (e.Data == null) return;
                lock (output) output.AppendLine(e.Data);
                string s = e.Data.Trim();
                if (build && (s.StartsWith("Compiling ") || s.StartsWith("test result:")))
                    report(s.Replace("Compiling ", "正在編譯　"));
            };
            p.OutputDataReceived += collect;
            p.ErrorDataReceived += collect;
            p.Start(); p.BeginOutputReadLine(); p.BeginErrorReadLine();
            p.WaitForExit();
            string text = output.ToString().Trim();
            if (p.ExitCode != 0) {
                string hint = args.StartsWith("apply ") ? "最愛列與新版無法自動合併。" :
                    build ? "編譯或測試失敗，請確認 Rust、Visual Studio C++ 及 Windows SDK。" : "Git 操作失敗，請確認網路和官方版本。";
                throw new Exception(hint + "\r\n" + text.Substring(Math.Max(0, text.Length - 1100)));
            }
            return text;
        }
    }
    public Version Latest() {
        string tags = Run(Path.GetTempPath(), Git(), "ls-remote --tags --refs " + Repo);
        Version newest = null;
        foreach (Match m in Regex.Matches(tags, @"(?m)^[0-9a-f]{40}\s+refs/tags/v(\d+\.\d+\.\d+)\r?$")) {
            Version v;
            if (Version.TryParse(m.Groups[1].Value, out v) && (newest == null || v > newest)) newest = v;
        }
        if (newest == null) throw new Exception("沒有找到官方正式版。");
        return newest;
    }
    public void Prepare(string dir, Version version) {
        if (Directory.EnumerateFileSystemEntries(dir).Any()) throw new Exception("需要空的測試工作目錄。");
        string git = Git(), tag = "v" + version;
        report("下載官方正式版 " + version);
        Run(dir, git, "init -q");
        Run(dir, git, "fetch --no-tags --depth=1 " + Repo + " refs/tags/" + tag + ":refs/tags/" + tag + " " + BaseCommit);
        Run(dir, git, "checkout -q --detach refs/tags/" + tag);
        if (version.ToString() == "0.14.2" && Run(dir, git, "rev-parse HEAD") != KnownRelease)
            throw new Exception("官方 0.14.2 版本識別碼不符。");
        report("套用內建最愛列與停用自動更新的修改");
        using (var f = new FileStream(Path.Combine(dir, ".git", "favorites.patch"), FileMode.CreateNew))
        using (var data = typeof(Engine).Assembly.GetManifestResourceStream("favorites.patch")) data.CopyTo(f);
        Run(dir, git, "apply --3way --index .git/favorites.patch");
        Run(dir, git, "diff --cached --check");
    }
    public string Build(string dir, Version version) {
        string toolchain = File.ReadAllText(Path.Combine(dir,"rust-toolchain.toml"));
        var pin = Regex.Match(toolchain, @"(?m)^channel\s*=\s*""(\d+\.\d+\.\d+)""");
        if (!pin.Success) throw new Exception("無法辨識新版的 Rust 版本。");
        string rust = pin.Groups[1].Value;
        string cargo = Path.Combine(Rustup, "toolchains", rust + @"-x86_64-pc-windows-msvc\bin\cargo.exe");
        if (!File.Exists(cargo)) throw new Exception("請在開發電腦安裝 Rust " + rust + "、C++ Build Tools 和 Windows SDK。");
        report("編譯 Arke-F，首次執行會需要較長時間");
        Run(dir, cargo, "build --profile release-fast --locked --bin arke", true);
        string exe = Path.Combine(dir, @"target\release-fast\arke.exe");
        if (ReadVersion(exe) != version) throw new Exception("編譯版本不符，已停止更新。");
        report("測試書籤、選單、設定及自動更新狀態");
        // GPUI only records the selectors used by the layout tests with debug assertions.
        string results = Run(dir, cargo, "test --locked -p arke-app --lib -- favorites_bar tests::favorites:: quick_access::tests:: settings_panel::registry --test-threads=1", true);
        foreach (var test in new[]{"no_official_updates","bookmarks_ui_old_pins_and_drag_from_list","html_round_trip","import_once_restore_backup_and_leave_files_alone"})
            if (!results.Contains("::" + test + " ... ok")) throw new Exception("缺少必要的測試結果 " + test);
        return exe;
    }
    void CheckClosed() {
        if (!File.Exists(app)) throw new Exception("請將更新工具與 Arke-F.exe 放在同一個資料夾。");
        if ((File.GetAttributes(app) & FileAttributes.ReparsePoint) != 0) throw new Exception("請使用實際的執行檔。");
        try { using (File.Open(app, FileMode.Open, FileAccess.ReadWrite, FileShare.None)) {} }
        catch (IOException) { throw new Exception("請先關閉 Arke-F，包括通知區的背景程式。"); }
    }
    // Stage beside the destination so the final swap never crosses volumes.
    static void Swap(string source, string dest) {
        string temp = dest + "." + Guid.NewGuid().ToString("N") + ".tmp";
        try {
            File.Copy(source, temp);
            if (Hash(source) != Hash(temp)) throw new Exception("複製後檢查失敗。");
            if (File.Exists(dest)) File.Replace(temp, dest, null);
            else File.Move(temp, dest);
        } finally { if (File.Exists(temp)) File.Delete(temp); }
    }
    public void Install(string built, Version version) {
        CheckClosed();
        if (ReadVersion(built) != version || version <= Current) throw new Exception("版本不符或已是相同或更新版本。");
        report("備份舊版並替換執行檔");
        Directory.CreateDirectory(Path.GetDirectoryName(backup));
        Swap(app, backup);
        Swap(built, app);
    }
    public void Restore() {
        CheckClosed();
        if (Backup == null || Backup >= Current) throw new Exception("沒有可還原的舊版。");
        Swap(backup, app);
    }
    static void Clean(string dir) {
        foreach (string file in Directory.EnumerateFiles(dir)) {
            if ((File.GetAttributes(file) & FileAttributes.ReparsePoint) == 0) File.SetAttributes(file, FileAttributes.Normal);
            File.Delete(file);
        }
        foreach (string child in Directory.EnumerateDirectories(dir)) {
            if ((File.GetAttributes(child) & FileAttributes.ReparsePoint) != 0) Directory.Delete(child);
            else Clean(child);
        }
        Directory.Delete(dir);
    }
    public void Update(Version version) {
        CleanupWarning = null;
        CheckClosed();
        if (version <= Current) throw new Exception("已經是相同或更新版本。");
        string dir = Path.Combine(Path.GetDirectoryName(app), "af-" + Guid.NewGuid().ToString("N").Substring(0,12));
        if (Directory.Exists(dir)) throw new IOException("暫存位置已存在。");
        Directory.CreateDirectory(dir);
        try {
            Prepare(dir, version);
            Install(Build(dir, version), version);
        } finally {
            report("清理暫存檔案");
            try {
                if ((File.GetAttributes(dir) & FileAttributes.ReparsePoint) == 0) Clean(dir);
            } catch (Exception) { CleanupWarning="請手動清理暫存目錄 " + dir; report(CleanupWarning); }
        }
    }
}
}
