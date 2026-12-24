<p align="center">
  <img src="docs/images/icon.png" width="88" alt="QQQ Monitor 程序图标">
</p>

<h1 align="center">QQQ Monitor</h1>

<p align="center">
  <strong>Windows 实时性能监控与进程管理</strong><br>
  在屏幕边缘查看 CPU、内存、GPU 和帧率。管理 Windows 与 WSL 进程，通过 SSH 监控 Linux 主机，在资源持续紧张时收到通知。
</p>

<p align="center">
  <a href="README.md">English</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a>
</p>

**[下载 Windows x64 版](https://github.com/lengyc-Code/qqq_monitor/releases)** · [快速开始](#快速开始) · [迷你栏与帧率](#迷你栏与帧率) · [远程监控](#远程监控) · [告警](#告警) · [小工具](#小工具) · [主题与设置](#主题与设置) · [从源码构建](#从源码构建)

![总览显示 CPU、内存、磁盘读写、网络收发的实时读数与历史曲线](docs/images/overview.zh-CN.png)

*薄荷像素主题，曲线展示最近 60 秒的示例数据。*

## 快速开始

1. 在 [Releases](https://github.com/lengyc-Code/qqq_monitor/releases) 选择文件名以 `x86_64-pc-windows-msvc.zip` 结尾的发行包。运行环境为 Windows x64 和支持 DirectX 12 的显卡。
2. 完整解压，双击 `qqq_monitor.exe`。将 `themes` 文件夹和 EXE 放在一起，即可使用全部四套主题。
3. 在「总览」点击指标卡查看详情。右上角可切换 **60 秒、5 分钟、15 分钟** 的历史曲线。默认每秒采样一次。

| 想了解什么 | 从哪里看 |
| --- | --- |
| 哪个程序拖慢了电脑 | 在「进程」按 CPU 或内存排序，切换 Windows 和运行中的 WSL 发行版，搜索名称、PID、用户或命令行。 |
| CPU 总占用不高，为什么还会卡 | 在「CPU」查看最忙核心，点击热力图中的逻辑核心查看单核曲线。到「内存」核对可用容量。 |
| 显卡在忙什么 | 在「GPU」切换显卡，点击 3D、复制、视频编解码等引擎查看曲线，对照专用和共享显存。总使用率取最忙引擎的占用。 |
| 哪块盘在读写、哪个分区快满了 | 在「磁盘」按物理盘看读写速率，按本地卷看剩余空间和总容量。 |
| VPN 和物理网卡各用了多少流量 | 在「网络」选择网卡，查看实时收发速率和本次运行期间的累计流量。每个接口独立统计。 |

<details>
<summary>进程操作与数据状态</summary>

选中进程，使用工具栏或右键菜单调整优先级或结束进程。按 `Delete` 也会打开结束确认。Windows 操作使用当前账户权限，WSL 操作以 root 身份执行，支持强制结束。

打开「进程」时，Windows 列表每秒刷新，WSL 列表每 2 秒刷新。查看某个发行版的进程会使它保持运行。Windows 内存列显示专用工作集，WSL 显示驻留内存。

采集暂时中断时，曲线保留缺口，过期读数会标明距上次更新的时间。「设置」的状态区可查看采集诊断、历史内存占用并刷新设备。

</details>

## 迷你栏与帧率

把窗口拖到屏幕**顶部、左侧或右侧**，或点击底部状态栏的吸附按钮。置顶的迷你状态栏显示 CPU、内存、GPU 和显存，显卡跟随「GPU」页的选择。

![薄荷像素主题的顶部迷你状态栏](docs/images/dock-top.zh-CN.png)

- 在「帧率」开启**帧率监控**，然后切换到游戏。迷你栏会增加 FPS，帧率页同时显示平均和最长帧时间。切回 QQQ Monitor 时继续统计上一个应用。
- **拖动迷你栏的主体**可沿屏幕边缘移动，双击恢复主窗口。**拖动朝向桌面的边框或两端**可调整宽度或高度，拖动内侧的角可同时调整宽高。顶部、左侧和右侧分别记住位置和尺寸。分辨率或系统缩放变化时，迷你栏会自动适应屏幕工作区。
- 在「设置 → 迷你状态栏」分别调整背景和边框透明度，点击「应用并保存」。[查看曳尔沐来电侧栏](docs/images/dock-right.zh-CN.png)
- 程序默认**最小化到托盘**，点击托盘图标恢复窗口。开启开机自动启动后，默认登录时直接收进托盘。吸附状态下退出，下次常规启动会恢复迷你栏。

<details>
<summary>帧率权限、兼容性与全屏操作</summary>

帧率监控默认关闭。若页面提示权限不足，点击「以管理员身份重新启动」，或将账户加入 Windows 的 `Performance Log Users` 组后重新登录。

程序通过 Windows 事件跟踪读取 DXGI 和 Direct3D 9 的画面呈现事件。帧时间是相邻两次呈现的间隔。Vulkan 和 OpenGL 应用能否显示帧率取决于驱动是否通过 DXGI 呈现画面。

迷你栏所在显示器的前台应用进入全屏时，鼠标点击会穿过迷你栏。切回普通窗口即可再次拖动或展开迷你栏。

</details>

## 远程监控

在「远程」通过 SSH 监控多台 Linux 主机，最多可保存 64 台主机的连接配置。切换页面时各主机继续采样，可随时回看 CPU、内存、磁盘和网络曲线，检查负载、交换空间与文件系统容量。

1. 点击「添加主机」填写地址、端口和用户，或用「从 SSH 配置导入」读取 `~/.ssh/config`。
2. 选择密码、私钥文件或 SSH 代理。首次连接遇到未知主机密钥时，向主机管理员核对指纹后再信任。密钥变化时重新核对。
3. 选择主机、磁盘和网卡查看读数。远端使用 `sh`、`cat`、`df` 和 `/proc`，无需安装监控代理。网络中断时自动重连。

<details>
<summary>查看星夜主题的远程主机页面（示例数据）</summary>

![示例 Linux 主机的资源曲线与设备信息](docs/images/remote.zh-CN.png)

</details>

## 告警

例如，想在内存持续吃紧时收到提醒，可以在「告警 → 添加告警」选择**物理内存使用率高于 90%，持续 30 秒**。先用「发送测试通知」检查 Windows 通知。

- 本机和远程主机都支持规则。还可以监控卷剩余空间、网卡速率或前台应用 FPS 等指标。
- 可设置上限或下限。有效读数持续越界达到指定时长后触发通知，回到正常范围并保持相同时长后解除告警。同一规则两次通知至少间隔 1 分钟。
- 迷你栏和托盘模式下继续告警。点击通知打开主窗口，点击状态栏的告警数量查看触发中的规则。

## 小工具

| 工具 | 默认快捷键或入口 | 用法 |
| --- | --- | --- |
| 截图 | `Ctrl+Alt+A` | 拖动框选，单击截取整个显示器，`Esc` 取消。截图同时复制到剪贴板并保存为 PNG，默认保留 20 张。 |
| 便签 | `Ctrl+Alt+N` | 呼出置顶 Markdown 便签。`Ctrl+N` 新建，`Ctrl+E` 切换预览，`Ctrl+S` 立即保存。预览中可直接勾选任务。 |
| 剪贴板 | 小工具 → 剪贴板 | 默认关闭。开启后点击记录可重新复制文本、图片或文件列表。默认保留 50 条，退出即清空。 |
| 快捷指令 | 小工具 → 快捷指令 → 新建快捷指令 | 为一组 Windows PowerShell 命令指定工作目录和全局快捷键。在同一会话中依次执行，或在独立会话中并行启动。 |

<details>
<summary>快捷键、文件保留与命令会话</summary>

- 在各工具中可录制新的快捷键。截图、便签和快捷指令的快捷键在托盘及迷你栏模式下也有效。
- 从「小工具」开始截图会先隐藏主窗口。用快捷键或托盘菜单截图则保留当前画面。截图保留数量可选 10、20、50 或 100 张。
- 便签自动保存，每条对应一个 Markdown 文件。清空一条便签会移除对应的文件。
- 开启剪贴板记录时会读入当前内容。可保留 20、50、100 或 200 条，图片合计最多占 256 MiB。程序会跳过标记为私密的内容。
- 最多保存 32 条快捷指令，每条最多 32 行、合计 8000 个 UTF-8 字节。可显示 PowerShell 窗口或在后台运行。「终止」会结束该指令的全部会话及其启动的程序。退出 QQQ Monitor 后，已启动的会话继续运行。

</details>

## 主题与设置

在「设置 → 外观与语言」选择主题或切换简体中文、英语、日语，选择立即生效并保存。语言默认跟随 Windows。监控采样间隔可选 0.5、1 或 2 秒，调整后点击「应用并保存」。

<p align="center">
  <img src="docs/images/theme-icons.png" width="480" alt="从左到右为薄荷像素、曳尔沐来电、星夜、蜜桃花园的窗口图标">
</p>

| 主题 | 显示风格 |
| --- | --- |
| [薄荷像素](themes/mint/theme.toml)（默认） | 浅青色面板、像素数字和分段仪表 |
| [曳尔沐来电](themes/elyms/theme.toml) | 白色面板、渐变进度条和星光刻度 |
| [星夜](themes/luna/theme.toml) | 深蓝背景、青紫曲线和圆弧仪表 |
| [蜜桃花园](themes/momo/theme.toml) | 奶油色背景、花朵和横向进度条 |

侧栏看板娘会随负载和采集状态[切换表情](docs/images/mascot-moods.png)。标题栏、任务栏和托盘图标跟随主题。资源管理器中的 EXE 图标是眨眼的 MINT 和粉色波形。按[主题包指南](themes/README.md)修改本地主题后，点击「重新加载」即可预览。

在「设置」「帧率」「告警」和「小工具」中，可以点击开关或说明文字、拖动滑块，或用 `Tab` 选中后按空格切换。对勾表示开启，短横表示关闭，锁形图标表示暂时禁用。

<details>
<summary>设置和数据保存在哪里</summary>

| 内容 | 存放位置 |
| --- | --- |
| 设置、告警规则、快捷指令 | `%APPDATA%\qqq_monitor\config\config.toml` |
| 截图和便签 | `%LOCALAPPDATA%\qqq_monitor\data\screenshots` 和 `%LOCALAPPDATA%\qqq_monitor\data\notes` |
| 日志 | `%LOCALAPPDATA%\qqq_monitor\data\logs`，按日滚动，最多保留 7 个文件 |
| 远程主机密码和私钥口令 | Windows 凭据管理器中的 `qqq_monitor/ssh/<主机 ID>` |
| 通知快捷方式 | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\QQQ Monitor.lnk`，打开告警页或推送通知时创建或更新 |
| 监控历史与剪贴板记录 | 当前进程内存，退出时清空 |

</details>

## 命令行

在解压目录打开 PowerShell，按需运行其中一条。常规启动时，同一 EXE 再次启动会唤醒已有窗口。

```powershell
.\qqq_monitor.exe --page gpu
.\qqq_monitor.exe --dock right --theme elyms
.\qqq_monitor.exe --lang zh-CN --page overview --capture "$PWD\overview.png"
```

<details>
<summary>全部启动参数</summary>

| 参数 | 作用 |
| --- | --- |
| `--page PAGE` | 指定页面。可选 `overview`、`cpu`、`memory`、`gpu`、`frames`、`disk`、`network`、`processes`、`remote`、`alerts`、`tools`、`settings`。 |
| `--dock EDGE` | 以迷你栏启动。可选 `top`、`left`、`right`。 |
| `--theme ID`、`--themes-dir PATH` | 按文件夹名选择主题，或指定主题根目录。 |
| `--lang LANG` | 指定 `zh-CN`、`en` 或 `ja`。 |
| `--capture PATH` | 约 8 秒后把程序窗口保存为 PNG 并退出。目标目录须已存在。 |
| `--smoke-test` | 检查本机采集和 Windows 进程列表，成功时退出码为 0。 |
| `--autostart`、`--replace` | 分别用于登录启动、等待已有实例退出后重新启动。 |
| `--help` | 输出参数说明。 |

</details>

## 从源码构建

需要 Rust 1.99 或更新版本、`x86_64-pc-windows-msvc` 目标、Visual Studio C++ 生成工具和 Windows SDK。在项目根目录运行 `cargo run --locked --release`，生成的程序位于 `target\release\qqq_monitor.exe`。

<details>
<summary>开发检查与发行打包</summary>

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --release
cargo run --release -- --smoke-test
.\scripts\release.ps1 -PackageOnly
```

可选的 `cargo test -p qqq-platform-windows -- --ignored` 会在运行中的 WSL 发行版里验证进程操作，并发送真实桌面通知。

`-PackageOnly` 执行检查和打包，将便携 ZIP 写入 `target\dist`。发布使用 `-NotesFile PATH` 指定 Markdown 发行说明，可加 `-Draft` 创建草稿。发布前需登录 GitHub CLI，保持工作区干净，并确认当前分支 `main` 已包含 `origin/main` 的全部提交。脚本按 `Cargo.toml` 的版本推送分支和标签并上传发行包。

</details>

- [技术方案](docs/TECHNICAL_PLAN.md)涵盖指标口径、默认设置、界面行为和性能预算。
- [架构设计](docs/ARCHITECTURE.md)说明 Rust 工作区、采集线程、历史数据和扩展接口。
- [实施与验收](docs/IMPLEMENTATION_PLAN.md)列出运行时测试、Windows 集成检查和发行验收条件。

代码采用 [MIT 许可证](LICENSE)。内嵌的 [Noto Sans CJK SC](crates/qqq-ui/assets/fonts/LICENSE.txt) 和曳尔沐主题的 [Barlow SemiBold](themes/elyms/fonts/OFL.txt) 采用 SIL Open Font License。
