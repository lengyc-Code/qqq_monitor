# QQQ Monitor 主题包

一个主题包是 `themes/` 下的一个文件夹。运行时读取设置与素材，修改后点击「重新加载」即可生效。

[创建主题](#创建主题) · [配置与配色](#配置与配色) · [看板娘素材](#看板娘素材) · [看板娘文案](#看板娘文案) · [标题和字体](#标题和字体) · [页面字体](#页面字体) · [菜单图标](#菜单图标) · [吸附状态](#吸附状态) · [加载与排查](#加载与排查)

## 创建主题

1. 进入「设置 → 监控偏好 → 界面主题」，点击「打开目录」。
2. 复制 [luna](luna) 文件夹并改名为 `my-sky`。文件夹名是保存和选择主题时使用的 ID。
3. 编辑副本中的 `theme.toml`。修改 `name`、`name_zh` 和 `name_ja`，让预览卡显示新的名称。可以先改一项颜色或字号，再按需要替换素材。
4. 点击「重新加载」，选择新主题的预览卡。程序会保存所选 ID。继续修改同一个包时，重新加载会直接更新当前界面。

分享时复制整个主题文件夹。接收方将其放入主题目录，点击「重新加载」即可使用。

```text
themes/
└── my-sky/
    ├── theme.toml
    ├── mascot.png
    ├── about.png           （可选）
    ├── fonts/              （可选）
    │   ├── Header.otf
    │   └── Body.ttf
    └── icons/              （可选）
        └── cpu.png
```

## 配置与配色

`theme.toml` 使用 UTF-8，大小上限为 64 KiB。每个包都需要 `theme.toml` 和 `mascot.png`。配置文件的必填内容包括 `name`、`mascot`、`[style]` 和 `[colors]`。建议从 [mint](mint/theme.toml)、[luna](luna/theme.toml) 或 [momo](momo/theme.toml) 的完整配置开始。

| 字段 | 用途 |
| --- | --- |
| `name` | 默认显示名，也用于英语界面 |
| `name_zh`、`name_ja` | 可选的中文和日文显示名，省略时使用 `name` |
| `mascot` | 看板娘名称，和显示名一样使用 1 到 64 个字符的单行文本 |
| `style.dark` | `true` 为深色控件，`false` 为浅色控件 |
| `style.radius` | 0 为像素切角，1 到 32 为圆角半径 |
| `style.lift` | 0 到 8，控制投影偏移，0 为平面样式 |
| `style.card_padding` | 4 到 24，控制卡片内边距 |
| `style.motif` | 背景与页眉图案，可选 `sparkle`（闪光）、`star`（星星）、`flower`（花）、`heart`（心形） |

`[colors]` 下的颜色均为必填项，格式为 `"#RRGGBB"`。半径、偏移和间距使用逻辑像素。

| 配色字段 | 用途 |
| --- | --- |
| `page`、`pattern`、`paper`、`well` | 页面、底纹、卡片与内嵌区域 |
| `ink`、`muted`、`on_primary` | 正文、辅助文字、选中按钮上的文字 |
| `outline`、`line`、`shadow` | 轮廓、分隔线和投影 |
| `primary`、`accent`、`highlight`、`secondary` | 主色与 CPU、强调色与内存、磁盘与 GPU、网络与显存 |
| 上述四项对应的 `_soft` 颜色 | 标签底色、悬停与热力图底色 |
| `warm`、`good`、`warning`、`error` | 高负载、正常、警告和错误 |
| `rail`、`rail_panel`、`rail_hover`、`rail_edge`、`rail_shadow` | 侧栏和迷你栏的背景、按钮、悬停、边框与阴影 |
| `rail_text`、`rail_muted` | 侧栏和迷你栏的正文与辅助文字 |
| `band`、`band_dot` | 角色背景条与网点 |
| `mark`、`code`、`link` | 便签 Markdown 标记、代码与链接 |

## 看板娘素材

`mascot.png` 是一张三列两行的 PNG 图集。宽度为 3 的倍数，高度为 2 的倍数，六格等大。推荐透明背景、统一角色位置，每格留出少量边缘。示例尺寸为 279 × 156 或 1536 × 1024。侧栏按原比例缩放到 93 × 78 的画布，水平居中并底部对齐。

| 位置 | 左 | 中 | 右 |
| --- | --- | --- | --- |
| 上排 | 悠闲 | 采集异常 | 忙碌 |
| 下排 | 平静 | 超载 | 等待 |

![六格表情图集](mint/mascot.png)

「关于」优先使用 `about.png`，省略时使用下排左侧的平静表情。`mascot.png` 和 `about.png` 各自最大 16 MiB，宽高上限均为 4096 像素。菜单图标的尺寸见[菜单图标](#菜单图标)。

## 看板娘文案

以下各节均可选。示例按用途分开列出，复制时把字段合并到对应的表，每个表名写一次。

```toml
[speech.default]
caption = "{name}"

[speech.zh]
caption = "观星员 · {name}"
hover = "{name} 会根据 CPU 和内存读数切换表情"
waiting = "星图展开中…\n等一等读数吧"
trouble = "有颗星失联了…\n去设置看看吧"
cpu_hot = "CPU {cpu}%！\n魔法阵快转飞啦"
memory_full = "内存 {memory}%\n星图快塞满了！"
busy = "今晚好忙呀！\nCPU {cpu}%  内存 {memory}%"
relaxed = "CPU 才 {cpu}%～\n一起数星星吧"
calm = "夜空很平静\nCPU {cpu}%  内存 {memory}%"

[speech.en]
relaxed = "CPU at {cpu}%\nCount stars with me?"

[speech.ja]
relaxed = "CPU は {cpu}%\n一緒に星を数えよう"
```

每条文案优先使用当前语言的 `speech.zh`、`speech.en` 或 `speech.ja`，其次使用 `speech.default`，最后使用程序自带的对应语言文案。`{name}` 代表 `mascot`。`{cpu}` 和 `{memory}` 代表四舍五入后的使用率数字，百分号由文案提供，缺失读数显示 `—`。

| 按优先级匹配的字段 | 触发条件 |
| --- | --- |
| `waiting` | CPU 或内存还在等待读数 |
| `trouble` | 采集器报告错误 |
| `cpu_hot` | CPU 至少 85% |
| `memory_full` | 内存至少 90% |
| `busy` | CPU 至少 50% 或内存至少 75% |
| `relaxed` | CPU 低于 15% |
| `calm` | 其余情况 |

`cpu_hot` 和 `memory_full` 共用超载表情。每条文案为 1 到 256 个字符。气泡显示两行，双引号内用 `\n` 换行，超出时悬停可读全文。`caption` 为单行名牌，`hover` 为悬停提示。

## 标题和字体

```toml
[title]
text = "星空小站"
subtitle = "QQQ MONITOR"
tagline = "性能监控"
window = "星空小站 · QQQ Monitor"
font = "ui"
size = 26
subtitle_size = 14
show_motif = true
shadow = true
color = "#ABEDFF"
subtitle_color = "#C2B7FC"
shadow_color = "#8461CB"

[fonts]
# ui_file = "Body.ttf"
body_size = 14
heading_size = 22
nav_size = 14
bubble_size = 12
```

| 字段 | 用途 |
| --- | --- |
| `title.text`、`title.subtitle` | 侧栏主副标题，默认 `QQQ` 和 `MONITOR`。副标题填空字符串可隐藏 |
| `title.tagline`、`title.window` | 菜单上方的说明和主窗口标题，默认使用当前界面语言。说明填空字符串可隐藏 |
| `title.font` | 侧栏主副标题使用 `pixel`（默认像素字）、`ui`（界面字体）、`mono`（等宽字体）或包内字体文件名，如 `"Header.otf"` |
| `title.size`、`title.subtitle_size` | 主标题 12 到 36，默认 28。副标题 10 到 20，默认 14 |
| `title.show_motif`、`title.shadow` | 显示标题旁的装饰和主标题投影，默认均开启 |
| `title.color`、`title.subtitle_color`、`title.shadow_color` | 主标题、副标题和投影颜色，依次默认使用 `primary`、`rail_muted` 和 `accent` |
| `fonts.ui_file` | 优先使用的界面字体文件名，缺少的字形由语言字体和内置字体补齐 |
| `fonts.body_size`、`fonts.heading_size` | 默认正文及标准按钮 11 到 18，页面标题 16 到 30 |
| `fonts.nav_size`、`fonts.bubble_size` | 侧栏菜单 11 到 18，气泡 10 到 16 |

标题文字最多 64 个字符，使用单行文本。字号填整数。像素字按屏幕缩放比例对齐整像素，遇到中文、日文等缺少的字形会使用界面字体。Windows 负责绘制系统标题栏、托盘菜单和系统通知中的文字。

## 页面字体

`[fonts]` 定义全局字体。`[page_fonts.overview]` 等表只填写要覆盖的字段。下例放大总览的指标数字、进程表和便签正文。使用本地字体时，先把文件放进 `fonts/`，再去掉示例中相应行开头的 `#`，填入实际文件名。

```toml
[fonts]
# ui_file = "Body.ttf"
# mono_file = "Code.ttf"
heading_font = "ui"
heading_size = 22
section_font = "ui"
section_size = 14
kicker_font = "mono"
kicker_size = 13
value_font = "ui"
value_size = 24
value_shadow = false
axis_font = "mono"
axis_size = 13
body_size = 14
detail_size = 12
label_size = 13
small_size = 11
mono_size = 13

[page_fonts.overview]
# value_font = "Numbers.otf"
value_size = 27
heading_size = 24

[page_fonts.processes]
label_size = 16

[page_fonts.note]
body_size = 16
mono_size = 14

[page_fonts.dock]
value_font = "mono"
value_size = 23
```

### 选择字体

把 TTF 或 OTF 文件放在主题包的 `fonts/` 目录，在配置里填写文件名。每个文件包含一种字体，最大 32 MiB，单包引用的字体合计最大 64 MiB。同一个文件供多个位置使用时只读取一次。保存后点击「重新加载」即可切换字体。

- `ui_file` 设置正文、按钮、表格和说明文字使用的字体。`mono_file` 设置等宽字体，用于代码、快捷指令和选择 `mono` 的文字。
- `heading_font`、`section_font`、`axis_font` 支持 `"ui"`、`"mono"` 或文件名。默认使用 `"ui"`。
- `kicker_font` 和 `value_font` 还可指定 `"pixel"`。这两项默认使用像素字，配置 `ui_file` 时默认跟随界面字体。显式指定的字体优先。
- `value_shadow` 控制主指标投影，默认开启。吸附栏数值的投影由 `dock.shadow` 控制。

| 字号字段 | 对应位置 | 范围 | 省略时 |
| --- | --- | --- | --- |
| `heading_size` | 页面主标题、便签一级标题 | 16 到 30 | 22 |
| `kicker_size` | 英文页眉、核心编号、关于页版本号 | 9 到 18 | 11 |
| `value_size` | 指标大数字、热力格、磁盘用量、吸附栏数字 | 12 到 36 | 21 |
| `section_size` | 图表和分区标题 | 11 到 20 | 正文字号 |
| `body_size` | 正文、输入框、按钮和时间范围选项 | 11 到 18 | 14 |
| `label_size` | 卡片标签、设备信息值、进程表、剪贴板预览 | 10 到 17 | 正文减 1 |
| `detail_size` | 页面说明、图例、卡片详情、底部状态栏、顶部吸附栏标签 | 10 到 16 | 正文减 2，最小 10 |
| `small_size` | 实时状态、看板娘名牌、侧边吸附栏标签 | 9 到 15 | 正文减 3，最小 9 |
| `axis_size` | 历史图表的横纵轴刻度 | 9 到 18 | 正文字号 |
| `mono_size` | 代码和快捷指令 | 10 到 18 | 正文减 1 |

热力格、磁盘用量和吸附栏采用主指标字号的三分之二。数值按可用空间缩放，进程表按字体测量列宽和行高。`nav_size` 和 `bubble_size` 属于全局侧栏，填在 `[fonts]` 中。底部状态栏也使用全局字体。

### 按页面覆盖

| 表名中 `page_fonts.` 后的名称 | 作用范围 |
| --- | --- |
| `overview`、`cpu`、`memory`、`gpu`、`frames`、`disk`、`network` | 总览和六个指标页 |
| `processes`、`remote`、`alerts`、`settings` | 进程、远程、告警、设置及对应弹窗 |
| `tools` | 小工具页及其四个标签页的默认值 |
| `screenshots`、`clipboard`、`notes`、`commands` | 截图库、剪贴板、便签列表、快捷指令及编辑弹窗，优先采用各自的配置，再取 `tools` 和全局配置 |
| `note` | 独立便签窗口，含 Markdown 编辑与预览 |
| `dock` | 顶部及左右吸附栏，使用 `value_font`、`value_size`、`detail_size`、`small_size` 和界面字体 |
| `capture` | 截图选区的操作提示和尺寸标签，使用 `ui_file` 与 `body_size`。Windows 在当前进程内临时加载字体，无法加载时使用系统界面字体 |

## 菜单图标

```toml
[icons]
logo = "sparkle"
tagline = "star"
# cpu = "cpu.png"
overview = [
  "...###...",
  "..##...o.",
  ".##...ooo",
  "##o....o.",
  "##o......",
  ".##o....#",
  ".###oo.##",
  "..######.",
  "....##...",
]
```

菜单从上到下的字段为 `overview`、`cpu`、`memory`、`gpu`、`frames`、`disk`、`network`、`processes`、`remote`、`alerts`、`tools`、`settings`。`logo` 和 `tagline` 对应主标题和菜单说明旁的装饰。顶部吸附栏共用 CPU、内存、GPU 和帧率图标，`vram` 控制显存图标。`expand` 为吸附栏的展开按钮。

每个字段任选一种写法。

- 内置图案名可用 `star`、`heart`、`flower`、`sparkle`、`cpu`、`memory`、`gpu`、`frames`、`disk`、`network`、`process`、`remote`、`bell`、`tools`、`gear`、`clock`、`expand`、`camera`、`clipboard`、`note`、`terminal`、`pen`、`eye`、`list`、`check`。
- 像素图由 9 行组成，每行 9 个字符。`.` 透明，`#` 使用前景色，`o` 使用强调色。选中和悬停配色跟随按钮。
- PNG 文件放在本包的 `icons/` 内，字段填写文件名。使用正方形 PNG，边长最大 512 像素，文件最大 1 MiB。图片保持原色和透明度，推荐在菜单选中与未选中两种底色上检查效果。

## 吸附状态

```toml
[dock]
top = "solid"
side = "arc"
thickness = 4
show_icons = true
shadow = false
background = "#101127"
border = "#9183D6"
track = "#363560"
text = "#F4F3FF"
label = "#C9C7EB"
separator = "#585488"
cpu = "#75E7FA"
memory = "#C8A2FF"
gpu = "#FFD577"
vram = "#88AAFF"
fps = "#80E6BB"
```

| 字段 | 用途 |
| --- | --- |
| `top` | 顶部横条可选 `segments`（默认分段条）或 `solid`（连续条） |
| `side` | 左右竖条可选 `dial`（默认分段像素环）、`arc`（平滑圆弧）或 `bar`（数值下的横条） |
| `segments` | 分段数 5 到 24，省略时横条根据宽度分段，像素环为 10 段 |
| `thickness` | 进度条高度和圆环宽度，整数 2 到 6 |
| `show_icons`、`shadow` | 顶部指标图标和数值投影，默认均开启 |
| `background`、`border`、`track` | 背景、描边、进度底色 |
| `text`、`label`、`separator` | 数值、辅助文字与过期读数、分隔线与拖动手柄 |
| `cpu`、`memory`、`gpu`、`vram`、`fps` | 各指标的正常进度色 |

颜色使用 `"#RRGGBB"`，省略时沿用主题配色。高负载和低帧率使用 `colors.warm` 与 `colors.error`。可对照 [薄荷像素](mint/theme.toml)、[星夜](luna/theme.toml) 和 [蜜桃花园](momo/theme.toml) 查看三种竖条效果。

## 加载与排查

程序在启动和点击「重新加载」时扫描主题根目录的直接子目录。根目录按以下顺序确定。

1. `--themes-dir` 指定的目录，仅对本次运行生效。
2. `qqq_monitor.exe` 旁的 `themes` 文件夹。
3. 在 Cargo 构建目录中运行且 EXE 旁缺少 `themes` 时，使用工作区根目录下的 `themes`。

`--theme` 接受主题 ID。例如，主题配置放在 `D:\QQQ Themes\my-sky\theme.toml` 时，在程序所在目录执行以下命令。

```powershell
.\qqq_monitor.exe --themes-dir "D:\QQQ Themes" --theme my-sky
```

也可以在项目根目录用截图模式检查主题。截图完成后程序会自动退出。

```powershell
cargo run -- --theme momo --page overview --capture "$PWD\target\overview.png"
cargo run -- --theme luna --dock right --capture "$PWD\target\dock-right.png"
```

| 现象 | 检查方法 |
| --- | --- |
| 预览卡里找不到主题 | 用「打开目录」确认当前根目录。检查 `my-sky/theme.toml` 和 `my-sky/mascot.png` 是否直接位于主题文件夹内，再展开「主题包加载问题」查看详情 |
| 重新加载后仍显示原来的样式 | 当前包校验失败时保留上次成功加载的内容。按提示修正配置或素材，保存后再次点击「重新加载」 |
| 保存的主题暂时显示为薄荷像素 | 所选文件夹缺失时保留原 ID，用薄荷像素代替。将文件夹放回原目录后重新加载。外部 `mint` 包缺失时使用程序内置的应急主题 |
| 指定 `--theme` 后启动报错 | 命令行指定的 ID 需要匹配可用主题。核对目录名和大小写，并按启动提示修正包内文件 |
| 字体或图标加载失败 | 在 `fonts/` 或 `icons/` 下放置普通文件，配置里只填文件名。检查扩展名、文件大小和图片尺寸 |
| 某个页面的字号与全局设置不同 | 先查看对应的 `[page_fonts.…]` 表。小工具标签页还会继承 `[page_fonts.tools]` 中的设置 |
