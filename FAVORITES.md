# Arke-F 的上方「我的最愛」

`arke-f` 開發分支已合併 [Koimsurai/Arke 0.14.2](https://github.com/Koimsurai/Arke/releases/tag/v0.14.2)，保留上方最愛列及停用官方自動更新的修改。

## 雙擊更新與攜帶方式

從 GitHub [下載 Arke-F-Updater.exe](https://github.com/louydo-svg/Arke/raw/refs/heads/arke-f/Release/Arke-F-Updater.exe) 後，請放在現有的 Arke-F.exe 旁邊。這個工具用於更新已經存在的主程式，首次自行編譯請見下方「在 Windows 重新編譯」。

只帶走 Release 裡的 Arke-F.exe 就能使用。要在其他電腦更新，可將 Arke-F-Updater.exe 一起放在旁邊。不要複製 data、portable、portable.txt 或個人設定。每台電腦使用自己 Windows 帳戶的 Arke 資料，已使用過官方 Arke 的電腦會沿用其設定，首次建立上方書籤時會複製該機的原有最愛。

1. 在開發電腦關閉 Arke-F，包含通知區的背景程式。雙擊「Arke-F-Updater.exe」，按「檢查更新」。只會在按下後連線至 Koimsurai/Arke 查詢正式版本標籤。
2. 出現新版時，按「開始更新」並確認。更新工具會下載官方原始碼，套用內建修改，編譯並測試。請保留約 25 GB 空間，使用可寫入的本機磁碟。遇到衝突、版本不符或測試失敗就停止。原始開發分支不會被切換或改寫。
3. 成功後開啟同一資料夾的 Arke-F.exe。若要返回上一版，關閉主程式並按「還原舊版」。本機只留最近一份備份，位置在 %LOCALAPPDATA%\Arke-F-Updater\Arke-F.previous.exe。還原只換回程式，書籤及設定不變。
4. 更新需要 Git for Windows 或 GitHub Desktop、對應版本的 Rust、Visual Studio C++ Build Tools 與 Windows SDK。其他電腦若沒有工具，從開發電腦直接複製更新後的 Arke-F.exe 即可。更新工具本身使用 Windows 的 .NET Framework。

更新工具原始碼在 tools/arke-f-updater。Engine.cs 處理版本、下載、合併、編譯、測試、備份與還原，Window.cs 提供繁體中文介面。從專案根目錄執行 PowerShell 的 `.\tools\arke-f-updater\build.ps1` 可重新製作更新工具。內建修改取自 06c1ea9 到 c8a00a20 的差異。將來若再修改最愛列，需要重新選定基底及客製提交、核對修改檔雜湊並重新編譯工具。舊工具無法自動取得未收錄的客製修改。

## 使用方式

請先從通知區結束仍在背景執行的官方 Arke，再開啟 `D:\ARKE-F\Release\Arke-F.exe`。原版可能接手另一份 Arke 的開啟要求。兩版仍共用原本的視窗偏好及左側最愛設定。若使用其他目錄的可攜版，請先備份其 data 目錄。

1. 開啟一般檔案清單，由上到下依序為最愛列、網址列（路徑列）、檔案清單。雙窗格的兩邊共用同一份書籤，各自在自己的窗格開啟資料夾。書籤列空白處按右鍵也能新增。
2. 把檔案或資料夾拖到「＋」，或在清單的檔案上按右鍵選「加入上方我的最愛」。按「＋」也能挑選檔案、加入目前資料夾、輸入完整路徑或建立分類。
3. 點一下捷徑就會開啟目標。檔案交給系統預設程式，實體資料夾在 Arke 裡開啟。點有箭頭的分類則展開下拉選單，可再增加子分類。按右側「⋯」查看全部。
4. 拖到分類名稱上會放進該分類，拖到兩項之間可以排序。從下拉選單拖到上方「＋」可移回最外層。分類不能拖進自己的子分類。
5. 在書籤上按右鍵可改顯示名稱、編輯捷徑路徑或移除。移除分類會連同裡面的書籤紀錄一起移除。原始檔案不會改名、搬移或刪除。

## 匯出、匯入和備份

- 在 Arke「設定 → 一般 → 上方書籤列」選「匯出 HTML…」。在 Windows 另存新檔視窗選位置及新檔名，例如 `D:\我的最愛備份.html`。為保護現有檔案，不覆寫同名檔案。
- 「匯入 HTML…」可選 .html 或 .htm。使用 UTF-8 的 Netscape 書籤結構，支援 H3 分類、DL 內的子項目及 A 標籤中的 file 連結。一般網頁網址會略過。檔案上限 16 MB，分類最多 24 層。匯入會附加至最外層，重複匯入會有重複項目。
- 匯入時，若最外層有工具列標記 PERSONAL_TOOLBAR_FOLDER，或只有一個叫「書籤列」等常見名稱的分類，會將該層的項目依原順序放上書籤列，保留內部子分類。新版 Arke-F 自己匯出的 HTML 有識別標記，使用者自訂的同名分類會保留。
- 先前匯入的分類可按右鍵選「解散分類，保留所有書籤」，一次將內容移到上一層的原位置。已手動整理好的書籤不需重新匯入。
- HTML 僅含名稱及路徑，沒有檔案內容。備份可能透露姓名、磁碟機或網路分享位置，請妥善保管。換電腦後可用右鍵修正失效路徑。請只開啟信任的捷徑。
- 第一次讀完原設定後，從圖塊及釘選清單複製路徑和自訂名稱。此後左側與上方各自管理。清空上方仍會保留空清單，避免下一次啟動重複匯入。
- 一般安裝的書籤檔在 `%APPDATA%\Arke\favorites.json`。可攜版使用執行檔旁的 `data` 目錄。若舊版使用不同的設定目錄，必須先確認兩版讀到同一份原設定。書籤不會寫進 `settings.json`。
- 每次更改先將上一版存成 `favorites.json.bak`，再以暫存檔替換主檔。讀取失敗時先檢查備份，若有效會保留損毀的原檔並還原上一版。兩份都讀不到時停止寫入。若想手動還原，先關閉所有 Arke-F 視窗並另外備份兩份檔案，再將備份複製成主檔。

## 修改位置

| 檔案（相對於 crates/app/src） | 用途 |
| --- | --- |
| explorer/favorites_bar/model.rs | 分類、路徑、拖曳排序、檢查循環、讀寫與還原 |
| explorer/favorites_bar/html.rs | HTML 書籤轉換、字元轉義、file URL |
| explorer/favorites_bar/icons.rs | 使用 Arke 原有磁碟與資料夾圖示，背景讀取 Windows 檔案、程式和捷徑圖示。無法取得時依副檔名顯示備用圖示 |
| workspace/settings_panel/general.rs、registry.rs | 將書籤管理按鈕和結果訊息放在原本「一般」設定頁的語言選項下方 |
| explorer/favorites_bar/mod.rs | 第一次複製左欄、各視窗共用資料、輸入及開啟目標 |
| explorer/favorites_bar/view.rs | 書籤列、下拉選單、右鍵、拖放 |
| explorer/favorites_bar/tests.rs、ui_tests.rs | 資料測試與模擬操作 |
| explorer.rs、explorer/view.rs | 註冊模組、每一窗格的選單狀態。先顯示 bookmarks_bar，再顯示 render_pane_bar，讓最愛列位於網址列上方 |
| explorer/menu.rs、explorer/menu/build.rs、explorer/menu/commands.rs | 在原本的最愛操作旁加入獨立指令 |
| tests/favorites.rs | 接入既有視窗測試環境 |
| build_info.rs、lib.rs、update.rs、workspace/update_page.rs | 固定留空發行來源、跳過待安裝更新、停止排程與手動檢查、顯示停用提示 |

另調整 `crates/app/Cargo.toml` 與根目錄 `Cargo.lock`，使用現有依賴套件 url、regex、tempfile。`.gitignore` 排除本機編譯的 Release/Arke-F.exe，避免在 GitHub Desktop 一併提交大型執行檔。客製版不會更動官方版的更新偏好。請將兩個執行檔分開存放，避免外部安裝程式覆寫。

## 在 Windows 重新編譯

使用 Visual Studio 2022 C++ Build Tools、Windows SDK 及 Rust 1.100.0，從專案根目錄開 PowerShell。

```powershell
cargo +1.100.0 test --locked -p arke-app --lib -- favorites_bar tests::favorites:: quick_access::tests:: settings_panel::registry --test-threads=1
cargo +1.100.0 build --profile release-fast --locked --bin arke
New-Item -ItemType Directory -Force Release
Copy-Item target\release-fast\arke.exe Release\Arke-F.exe
```

## 0.14.2 更新驗收

本次交付的 Release 主程式採用官方 v0.14.2（a272bf9b）及最愛列修改。開發分支的合併提交 d6de3f14 與測試副本的檔案樹相同。更新工具及操作說明另行提交。

- 透過工具查詢官方版本、下載並合併。合併後的檔案樹與獨立編譯副本一致。分段執行更新工具的編譯、測試、替換和還原，66 項相關測試通過。沒有跑完整專案測試。
- 測試副本從 0.14.1 更新到 0.14.2，還原後再次更新，確認書籤檔未變。實際啟動測試副本，確認最愛列在網址列上方。另測試錯誤版本、執行檔被鎖定及同版不重複更新。
- 更新正式執行檔後比對主程式及備份內容，確認工具畫面顯示目前及官方版本皆為 0.14.2，並提供還原 0.14.1。清除本次測試及編譯目錄。

## 0.14.1 的驗收紀錄

- Windows x64、Rust 1.100.0，使用專案的 release-fast 最佳化編譯。交換位置後，畫面測試會檢查最愛列、網址列、檔案清單的上下順序。下面的實機操作紀錄來自交換位置前的版本。
- 65 項相關自動測試通過，含舊最愛、快速存取、拖曳與改名、下拉選單、實體檔案保留、分類排序與防循環、HTML 往返、設定頁、備份復原和更新來源停用。未跑整個專案的其他測試。
- 新版從「設定 → 一般」匯入自製的 Clover 格式樣本，確認磁碟、資料夾、記事本與常用工具依序顯示各自的圖示，展開常用工具可看到計算機。從同一頁匯出後核對 HTML，順序與子分類均保留。未使用個人原始 Clover HTML 測試。
- 使用隔離的可攜版資料目錄模擬舊設定，沒有讀寫使用者日常的書籤檔。首次啟動複製一個中文資料夾和一個文字檔。實際點擊上方捷徑，正確開啟對應資料夾和 Windows 記事本。重開後核對書籤檔與原檔內容相同。用實際匯出與匯入對話框確認 HTML 可還原相同的名稱及路徑。
- 自動更新經程式碼及空白更新來源測試確認。未等待日後官方發布新版做線上升級測試。

## 合併官方新版時

主程式碼在 `D:\ARKE-F\crates\app\src\explorer\favorites_bar`。最愛列會一起編進執行檔。只複製這個資料夾會缺少上表列出的畫面、設定、選單及相依套件等修改。請避免整份覆蓋新版同名檔案，以免蓋掉官方修正。

建議在 GitHub Desktop 的 `arke-f` 分支把新增檔案和修改一起提交到本機。日後從這個版本建立測試分支，合併官方變更，Git 會自動保留可合併的部分。即使沒有衝突，也要重新編譯、確認最愛列在網址列上方、測試選單與匯入匯出，並確認自動更新仍然停用。

備用方法是將這次的 `Arke-F-06c1ea9.patch` 套到乾淨的官方原始碼。這份檔案含最愛列、設定、停用更新和說明文件，僅涵蓋製作當時的修改。先另外保存它，清理 target 時可能會刪掉。請勿在已經有相同修改的專案重複套用。

1. 匯出 HTML 並備份設定。若原始碼只有一筆提交，需要完整歷史時可用 `git fetch --unshallow origin`。
2. 在乾淨的官方測試分支執行 `git apply --check D:\ARKE-F\target\Arke-F-06c1ea9.patch`。如果報錯，依上表逐項合併。
3. 檢查通過才執行 `git apply D:\ARKE-F\target\Arke-F-06c1ea9.patch`。再照前面的步驟編譯與測試，檢查官方有沒有引進其他更新程序，確認成功後再替換執行檔。
