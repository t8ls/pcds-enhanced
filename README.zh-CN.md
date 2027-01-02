# The Planet Crafter · 专用服务器 – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [项目网站](https://t8ls.github.io/pcds-enhanced/zh-cn/) · [最新版本](https://github.com/t8ls/pcds-enhanced/releases/latest) · [报告问题](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **简体中文** · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [校验和](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · 更新了 HTTP 和 TLS 库。游戏机制和存档格式保持不变。

所有玩家都能在无人机站召回所有星球上的无人机。输入 `!pcds drones` 可查看各等级的数量。尚未分配给无人机的任务可转给优先级更高的需求。重新打开传送器列表即可查看新顺序。

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → 服务器设置 → 自动制造机范围（倍率） (1–10). 默认为 1 倍。设为 2 倍时，自动制造机和 T2 孵化器的范围为 40 米，T2 发射台为 30 米。游戏中的范围圈大小不变。

在 Windows 或 Linux 上搭建 The Planet Crafter 共享世界。只要服务器保持运行，即使你不在线，好友也能通过 Steam 加入。

**The Planet Crafter 2.210 · Steam 构建号 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Windows 和 Linux 版均已修复 Magnetaris 设施重新激活后不生产的问题。铝和冰的生产周期为 65 秒，食物为 80 秒。磁力工具发射光束时即可移动物体。另修复了雷击伤害和等离子体收集问题。 [设施指南](docs/MAGNETARIS.md)

## 13 种语言 · The Planet Crafter 2.210

启动器支持游戏界面的全部 13 种语言，默认为英语。服务器运行时也能在窗口顶部切换语言，当前标签页和未保存的更改都会保留。

将 UTF-8 编码的 JSON 文件放入 `Languages` 文件夹，再次打开语言列表即可加载。缺少翻译的条目会显示英文。服务器日志和 Windows 对话框的语言保持不变。 [指南 (EN)](packaging/windows/MUI-WORLDS.md)

### 世界 → 高级世界管理

停止服务器后，可以创建检查点、还原备份，或将检查点加载为独立的世界。

> 存档迁移是实验性功能。请另行备份，只用可丢弃的副本测试。在 Prime 的双人测试中，我们将存档转到本地游戏再传回服务器。两名玩家的物品都保留了，但游戏将房主 ID 重置为 0，服务器随后把另一名玩家设为了房主。

## 合作模式改进

修复了 Prime、Skeo 和 Toxicity 上的藻类生长问题，以及动物显示异常和漫游车在玩家上车前悬空的问题。向机器传送物品时会遵循筛选规则。连接舱室时，拆除的门窗会返还材料。各星球分别判定进度。

## 安装与配置

请自行安装对应版本的 Steam 游戏。下载包不含游戏文件或 Valve 库。更新前请先保存游戏，停止服务器，然后备份数据文件夹。

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. 安装 .NET Framework 4.8 和 Visual C++ x64 运行库。将 ZIP 解压到有写入权限的新文件夹，打开 `PCDS-Launcher.exe`。
2. 选择 Steam 游戏文件夹和单独的数据文件夹。加载并应用该文件夹的设置，然后启动测试世界。请私下分享邀请码，并保持启动器运行。

**服务器设置 → 加载文件夹设置 → 应用 → 概览 → 启动**

请按照启动器的提示找到 Steamworks 加载器。服务器仅限本机管理。Windows 版不支持第三方 WASM 插件或热更新。

[指南 (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · 服务器设置 / 概览</summary>

![服务器设置](https://t8ls.github.io/pcds-enhanced/launcher-zh-CN-1.png)

![概览](https://t8ls.github.io/pcds-enhanced/launcher-zh-CN-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

需要 glibc 2.35 或更高版本。将 ZIP 解压到新目录，以普通用户身份运行 `bash pcds-setup.sh`。可按需配置为系统服务。

[指南 (EN)](INSTALL.md) · [指南 (DE)](INSTALL.de.md)

## 常见问题

**好友需要安装模组吗？**

使用相同版本的原版 Steam 客户端即可。Windows 版通过 Steam 邀请加入，不支持通过 IP 地址直连。

**可以使用已有存档吗？**

将 JSON 副本导入单独的数据文件夹。请勿让服务器和游戏共用存档文件夹。

**无人在线时可以暂停世界吗？**

无人时暂停 · 启用此选项可暂停世界时间，服务器仍接受连接。

## [报告问题](https://github.com/t8ls/pcds-enhanced/issues/new)

请注明操作系统、版本、星球和复现步骤。请隐藏邀请码和私人路径。

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## 许可证

本项目基于 perara 和 PCDS 贡献者的工作，由社区独立维护，与 Miju Games 和 Valve 无隶属关系。

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [许可证](LICENSE) · [第三方声明](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
