# The Planet Crafter · 專用伺服器 – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [專案網站](https://t8ls.github.io/pcds-enhanced/zh-tw/) · [最新版本](https://github.com/t8ls/pcds-enhanced/releases/latest) · [回報問題](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · **繁體中文**

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [檢查碼](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · 已更新 HTTP 和 TLS 函式庫。遊戲機制和存檔格式維持不變。

所有玩家都能在無人機站召回所有星球上的無人機。輸入 `!pcds drones` 可查看各等級的數量。尚未指派給無人機的任務可轉給優先順序較高的需求。重新開啟傳送器清單即可查看新順序。

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → 伺服器設定 → 自動製造機範圍（倍率） (1–10). 預設為 1 倍。設為 2 倍時，自動製造機和 T2 孵化器的範圍為 40 公尺，T2 發射台為 30 公尺。遊戲中的範圍圈大小不變。

在 Windows 或 Linux 上架設 The Planet Crafter 共享世界。只要伺服器持續運作，即使你不在線上，好友也能透過 Steam 加入。

**The Planet Crafter 2.210 · Steam 組建編號 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Windows 和 Linux 版均已修正 Magnetaris 設施重新啟動後無法生產的問題。鋁和冰的生產週期為 65 秒，食物為 80 秒。磁力工具發射光束時即可移動物體。另修正了雷擊傷害與電漿收集問題。 [設施指南](docs/MAGNETARIS.md)

## 13 種語言 · The Planet Crafter 2.210

啟動器支援遊戲介面的全部 13 種語言，預設為英文。伺服器運作時也可以在視窗頂端切換語言，目前的分頁和尚未儲存的變更都會保留。

將 UTF-8 編碼的 JSON 檔案放入 `Languages` 資料夾，再次開啟語言清單即可載入。缺少翻譯的項目會顯示英文。伺服器記錄和 Windows 對話方塊的語言維持不變。 [指南 (EN)](packaging/windows/MUI-WORLDS.md)

### 世界 → 進階世界管理

停止伺服器後，可以建立檢查點、還原備份，或將檢查點載入為獨立的世界。

> 轉移存檔是實驗性功能。請另外備份，並只用可捨棄的副本測試。在 Prime 的雙人測試中，我們將存檔轉到本機遊戲再傳回伺服器。兩名玩家的物品都保留了，但遊戲將房主 ID 重設為 0，伺服器隨後將另一名玩家設為房主。

## 合作模式改進

修正了 Prime、Skeo 和 Toxicity 上的藻類生長問題，以及動物顯示異常和探勘車在玩家上車前懸空的問題。傳送物品到機器時會套用篩選規則。連接艙室時會退還拆除門窗的材料。每個星球的進度分開判定。

## 安裝與設定

請自行安裝對應版本的 Steam 遊戲。下載套件不含遊戲檔案或 Valve 程式庫。更新前請先儲存遊戲、停止伺服器，再備份資料夾中的所有伺服器資料。

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. 安裝 .NET Framework 4.8 和 Visual C++ x64 執行階段。將 ZIP 解壓縮到有寫入權限的新資料夾，開啟 `PCDS-Launcher.exe`。
2. 選取 Steam 遊戲資料夾和另一個存放伺服器資料的資料夾。載入並套用該資料夾的設定，再啟動測試世界。請私下分享邀請碼，並保持啟動器開啟。

**伺服器設定 → 載入資料夾設定 → 套用 → 概覽 → 啟動**

請依照啟動器的指示找到 Steamworks 載入器。伺服器僅限本機管理。Windows 版不支援第三方 WASM 外掛程式或熱更新。

[指南 (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · 伺服器設定 / 概覽</summary>

![伺服器設定](https://t8ls.github.io/pcds-enhanced/launcher-zh-TW-1.png)

![概覽](https://t8ls.github.io/pcds-enhanced/launcher-zh-TW-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

需要 glibc 2.35 或更新版本。將 ZIP 解壓縮到新目錄，以一般使用者身分執行 `bash pcds-setup.sh`。可視需要設為系統服務。

[指南 (EN)](INSTALL.md) · [指南 (DE)](INSTALL.de.md)

## 常見問題

**好友需要安裝模組嗎？**

使用相同版本的原版 Steam 用戶端即可。Windows 版透過 Steam 邀請加入，不支援以 IP 位址直接連線。

**可以使用現有的存檔嗎？**

將 JSON 副本匯入另一個資料夾。請勿讓伺服器和遊戲共用存檔資料夾。

**沒有人在線上時可以暫停世界嗎？**

無人時暫停 · 啟用這個選項即可暫停世界時間，伺服器仍接受連線。

## [回報問題](https://github.com/t8ls/pcds-enhanced/issues/new)

請提供作業系統、版本、星球和重現問題的步驟。請隱藏邀請碼與私人路徑。

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## 授權條款

本專案以 perara 和 PCDS 貢獻者的成果為基礎，由社群獨立維護，與 Miju Games 和 Valve 無隸屬關係。

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [授權條款](LICENSE) · [第三方聲明](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
