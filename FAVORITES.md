# Arke-F 0.15.2

本機分支 `codex/arke-f-0.15.2` 以官方 Arke v0.15.2（a49b6f81）為基礎。這次只在本機開發，沒有發布 GitHub 版本。

## 使用與攜帶

使用 Windows x64。解壓縮後開啟 Arke-F.exe。日常使用可以只複製主程式，想要在另一台電腦套用本機更新檔，可一併複製 Arke-F-Updater.exe。無須複製整個原始碼目錄，也無須安裝 Rust。

每台電腦的設定和書籤各自保留。不要帶走 data 資料夾、portable 或 portable.txt 標記檔。已有 Arke 的電腦會讀取當地設定。第一次使用前請完全關閉其他版本，包括通知區的背景程式。

## 上方最愛列

書籤列位於分頁下方、網址列上方，原側欄寬度與間距不變。在「設定 → 一般 → 上方書籤列」設定顯示方式。

- 最多 1 到 4 列，預設 2 列。寬度不足時自動換列，用不到的列不占空間。超過上限時，把滑鼠移到最愛列上捲動，或按右側「⋯」查看全部。
- 字級 12 到 16，預設 14。只改上方最愛列文字。選單與檔案清單仍使用 Arke 的設定。
- 按「＋」新增，或從檔案清單拖曳到列上。點檔案由預設程式開啟，點實際資料夾在 Arke 中瀏覽，點自建分類展開選單。可拖曳排序、拖入分類、在右鍵選單改名或移除。移除只改書籤紀錄，不移動或刪除目標。
- 由「設定 → 一般」匯入或匯出 HTML。匯入會附加項目，重複匯入也會重複添加。支援 Clover 書籤列以及多層分類。舊的外層分類可用「解散分類，保留所有書籤」。
- 上方書籤與左側獨立管理。上方資料通常位於 `%APPDATA%\Arke\favorites.json`，上一份紀錄為 `favorites.json.bak`。列數與字級存在 settings.json 的 bookmark_rows 與 bookmark_font。HTML 備份包含路徑，請妥善保管。

## 用已下載的新版在本機更新

1. 先取得可信來源提供的新版 Arke-F.exe 或包含一份 Arke-F.exe 的 ZIP，另存到下載資料夾。RAR 請先解壓縮。官方 Arke.exe 缺少客製功能，請勿直接覆蓋。
2. 關閉主程式，包括通知區的背景程式。執行舊版主程式旁的「Arke-F-Updater.exe」。請使用 0.15.2 隨附的新工具。
3. 按「選擇新版」或把更新檔拖到視窗。若工具旁只有一份 Arke-F-*.zip 或 Arke-F-數字開頭的新版 EXE，開啟工具會先檢查它。核對版本和檔案來源後按「開始更新」。
4. 工具檢查程式名稱、版本和選取後內容有無改變。這些檢查不代表已驗證發行者身分。只替換 Arke-F.exe，保留書籤、設定和下載檔。最近一份舊版放在 `%LOCALAPPDATA%\Arke-F-Updater\Arke-F.previous.exe`，可按「還原舊版」取回。還原不會倒回設定檔。
5. 更新工具不連線，不會在背景監看下載，也不會編譯原始碼。新功能或新版官方 Arke 仍需在開發機整合並製作一次 Arke-F，再把成品提供給其他電腦。程式本身維持停用官方更新。

## 修改位置

以下路徑除特別標示外均相對於 crates/app/src。

| 位置 | 用途 |
| --- | --- |
| explorer/favorites_bar/view.rs、ui_tests.rs | 自動換列、文字大小、捲動、書籤操作與畫面測試 |
| explorer/favorites_bar/mod.rs、model.rs、html.rs、icons.rs、tests.rs | 共用書籤、讀寫備份、匯入匯出、圖示及資料測試 |
| settings.rs、settings/read.rs | 讀寫兩個本機顯示設定 |
| workspace/settings_panel/general.rs、registry.rs | 最愛列設定與匯入匯出、預設值及搜尋 |
| explorer.rs、explorer/view.rs、tests/favorites.rs | 接入每個窗格和測試環境 |
| explorer/menu.rs、explorer/menu/build.rs、explorer/menu/commands.rs、menu_entries.rs | 接入新版右鍵選單、圖示及指令 |
| build_info.rs、lib.rs、update.rs、workspace/update_page.rs | 關閉官方更新來源、啟動套用、排程和下載 |
| crates/app/arke.rc（專案根目錄起） | Windows 版本資訊標示為 Arke-F |
| Cargo.lock、crates/app/Cargo.toml（專案根目錄起） | 保留新版套件與客製功能所需的依賴 |
| tools/arke-f-updater（專案根目錄起） | Engine.cs 本機更新、Window.cs 操作介面、build.ps1 建置工具 |

## 開發機重新製作

在已安裝 Rust 1.100.0、Visual Studio C++ Build Tools、Windows SDK 的開發機，從專案根目錄執行。先將成品放在暫存目錄，驗證通過後再更新。測試資料和編譯目錄不需要帶走。

```powershell
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'target\bar-layout'
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
cargo +1.100.0 test --locked -p arke-app --lib -- favorites_bar tests::favorites:: quick_access::tests:: settings_panel::registry --test-threads=1
cargo +1.100.0 build --locked --profile release-fast --bin arke
.\tools\arke-f-updater\build.ps1 -Destination target\bar-layout\desktop
```

主程式輸出為 `target\bar-layout\release-fast\arke.exe`。舊版 06c1ea9 修改檔只適用於先前的客製內容，無法涵蓋 0.15.2 的相容性調整或本機更新工具。未來升級請保留本機提交，在新分支合併官方變更，檢查右鍵選單、設定、書籤、更新來源與執行檔版本後再交付。
## 0.15.2 本機驗證

- 已改用新版的 place_visual 顯示磁碟，檔案選擇視窗指定 folders 為 false。上列指令篩選的 72 項測試全部通過。
- 實際在獨立資料夾使用 48 筆長名稱書籤，兩列可捲至第 48 筆，改為四列與字級 12 後確認排版與設定存檔。
- 以原位置的 0.14.1 副本測試 ZIP 升級、還原、EXE 再升級，核對書籤與執行檔內容。測試占用檔案、相同版本及缺少主程式的 ZIP 均被拒絕。
