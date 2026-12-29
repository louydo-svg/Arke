using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Security.Cryptography;

namespace ArkeF {
public sealed class Engine {
    const long MaxBytes = 256L * 1024 * 1024;
    readonly string app, backup;
    readonly Action<string> report;
    public Engine(string folder, string storage, Action<string> progress) {
        app = Path.Combine(Path.GetFullPath(folder), "Arke-F.exe");
        backup = Path.Combine(storage, "Arke-F.previous.exe");
        report = progress ?? delegate {};
    }
    public static Engine ForDesktop(Action<string> progress) {
        return new Engine(AppDomain.CurrentDomain.BaseDirectory, Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Arke-F-Updater"), progress);
    }
    public static Version ReadVersion(string path) {
        if (!File.Exists(path)) return null;
        var info = FileVersionInfo.GetVersionInfo(path);
        return new Version(info.FileMajorPart, info.FileMinorPart, info.FileBuildPart);
    }
    public Version Current { get { return ReadVersion(app); } }
    public Version Backup { get { return ReadVersion(backup); } }
    static string Hash(string path) {
        using (var file = File.OpenRead(path))
        using (var h = SHA256.Create()) return BitConverter.ToString(h.ComputeHash(file)).Replace("-", "");
    }
    public sealed class Package {
        public readonly string Path, Digest;
        public readonly Version Version;
        internal Package(string path, string digest, Version version) {
            Path = path; Digest = digest; Version = version;
        }
    }
    static void CopyBounded(Stream source, Stream dest, long length) {
        if (length <= 0 || length > MaxBytes) throw new InvalidDataException("主程式大小異常。");
        var block = new byte[81920];
        int n;
        while ((n=source.Read(block,0,block.Length)) > 0) {
            if (dest.Position+n > length) throw new InvalidDataException("解壓縮後長度異常。");
            dest.Write(block,0,n);
        }
        if (dest.Position!=length) throw new InvalidDataException("檔案不完整，請重新下載。");
        dest.Flush();
    }
    // Never use archive paths as destinations. Extract just the main binary.
    static void Extract(string path, string dest) {
        using (var source = File.OpenRead(path))
        using (var output = new FileStream(dest, FileMode.CreateNew, FileAccess.Write)) {
            if (path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)) {
                CopyBounded(source,output,source.Length);
                return;
            }
            if (!path.EndsWith(".zip",StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("請選擇新版 EXE 或 ZIP。RAR 請先解壓縮。");
            using (var zip = new ZipArchive(source,ZipArchiveMode.Read)) {
                var files = zip.Entries.Where(e => String.Equals(
                    Path.GetFileName(e.FullName),"Arke-F.exe",StringComparison.OrdinalIgnoreCase)).ToList();
                if (files.Count!=1) throw new InvalidDataException("ZIP 必須包含一個 Arke-F.exe。");
                using (var stream = files[0].Open()) CopyBounded(stream,output,files[0].Length);
            }
        }
    }
    static string Unique(string around) { return around+"."+Guid.NewGuid().ToString("N")+".tmp"; }
    public Package Inspect(string path) {
        path=Path.GetFullPath(path);
        if (!File.Exists(app)) throw new IOException("請先將工具放在 Arke-F.exe 旁邊。");
        if (String.Equals(path,app,StringComparison.OrdinalIgnoreCase))
            throw new IOException("這是目前的主程式，請選擇另外下載的新版。");
        string temp=Unique(app);
        try {
            report("檢查檔案與版本");
            Extract(path,temp);
            var info=FileVersionInfo.GetVersionInfo(temp);
            if (info.ProductName!="Arke-F" || info.OriginalFilename!="Arke-F.exe")
                throw new InvalidDataException("請選擇標示為 Arke-F 的客製版。無法使用官方 Arke 或舊格式的執行檔。");
            Version v=ReadVersion(temp);
            if (v<=Current) throw new InvalidDataException("所選版本 "+v+" 沒有比目前版本新。");
            return new Package(path,Hash(temp),v);
        } finally { File.Delete(temp); }
    }
    void CheckClosed() {
        if (!File.Exists(app)) throw new IOException("找不到 Arke-F.exe。");
        if ((File.GetAttributes(app)&FileAttributes.ReparsePoint)!=0) throw new IOException("請使用實際的主程式檔。");
        try { using (File.Open(app,FileMode.Open,FileAccess.ReadWrite,FileShare.None)) {} }
        catch (IOException) { throw new IOException("請完全結束 Arke-F，包含右下角通知區的背景程式，再試一次。"); }
    }
    static void SwapCopy(string source,string destination) {
        string temp=Unique(destination);
        try {
            File.Copy(source,temp);
            if (Hash(source)!=Hash(temp)) throw new IOException("副本比對失敗。");
            if (File.Exists(destination)) File.Replace(temp,destination,null);
            else File.Move(temp,destination);
        } finally { File.Delete(temp); }
    }
    public void Install(Package package) {
        CheckClosed();
        string temp=Unique(app);
        try {
            Extract(package.Path,temp);
            if (Hash(temp)!=package.Digest || ReadVersion(temp)!=package.Version || package.Version<=Current)
                throw new IOException("檔案或版本已改變，請重新選擇。");
            CheckClosed();
            report("備份目前的主程式");
            Directory.CreateDirectory(Path.GetDirectoryName(backup));
            SwapCopy(app,backup);
            report("替換主程式");
            File.Replace(temp,app,null);
        } finally { File.Delete(temp); }
    }
    public void Restore() {
        CheckClosed();
        if (Backup==null || Backup>=Current) throw new IOException("沒有可還原的舊版。");
        SwapCopy(backup,app);
    }
}
}
