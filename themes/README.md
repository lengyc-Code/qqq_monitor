# QQQ Monitor 主题包

在「设置 → 外观与语言」点击预览卡即可应用并保存主题。主窗口、迷你状态栏、便签与截图选区共用主题配色。程序功能与安装步骤见[简体中文](../README.zh-CN.md)、[English](../README.md) 和 [日本語](../README.ja.md)。

| 随包主题 | 可参考的设置 |
| --- | --- |
| [薄荷像素](mint/theme.toml) | 默认主题，像素数字、分段仪表和[顶部迷你栏](../docs/images/dock-top.zh-CN.png) |
| [曳尔沐来电](elyms/theme.toml) | 页面字体、虹彩波纹、阈值渐变和[侧边圆弧仪表](../docs/images/dock-right.zh-CN.png) |
| [星夜](luna/theme.toml) | 深色面板、曲线和图例配色，可查看[远程页示例](../docs/images/remote.zh-CN.png) |
| [蜜桃花园](momo/theme.toml) | 浅色背景、花朵装饰与横向进度条 |

[创建主题](#创建主题) · [配置与配色](#配置与配色) · [看板娘素材](#看板娘素材) · [看板娘文案](#看板娘文案) · [标题和字体](#标题和字体) · [页面字体](#页面字体) · [窗口图标](#窗口图标) · [菜单图标](#菜单图标) · [吸附状态](#吸附状态) · [进度条阈值渐变](#进度条阈值渐变) · [加载与排查](#加载与排查)

## 创建主题

1. 进入「设置 → 外观与语言」，点击「打开主题目录」。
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
    ├── window.ico          （可选）
    ├── fonts/              （可选）
    │   ├── Header.otf
    │   └── Body.ttf
    └── icons/              （可选）
        └── cpu.png
```

## 配置与配色

`theme.toml` 使用 UTF-8，大小上限为 64 KiB。每个包都需要 `theme.toml` 和 `mascot.png`。配置文件的必填内容包括 `name`、`mascot`、`[style]` 和 `[colors]`。建议从 [mint](mint/theme.toml)、[elyms](elyms/theme.toml)、[luna](luna/theme.toml) 或 [momo](momo/theme.toml) 的完整配置开始。

| 字段 | 用途 |
| --- | --- |
| `name` | 默认显示名，也用于英语界面 |
| `name_zh`、`name_ja` | 可选的中文和日文显示名，省略时使用 `name` |
| `mascot` | 看板娘名称，和显示名一样使用 1 到 64 个字符的单行文本 |
| `style.dark` | `true` 为深色控件，`false` 为浅色控件 |
| `style.radius` | 0 为像素切角，1 到 32 为圆角半径 |
| `style.lift` | 0 到 8，控制投影偏移，0 为平面样式 |
| `style.card_padding` | 4 到 24，控制卡片内边距 |
| `style.progress` | 页面占用率进度条，可选 `segments`（默认分段条）或 `solid`（圆角连续条） |
| `style.heat_intensity` | 0 到 1，调节 CPU 热力格从浅底色到指标色的混合强度。浅色主题默认 1，深色主题默认 0.26 |
| `style.motif` | 背景与页眉图案，可选 `sparkle`（闪光）、`star`（星星）、`flower`（花）、`heart`（心形） |
| `style.ripple_colors` | 可选的三色渐变波纹。填写三个 `"#RRGGBB"` 色值，波纹在页面底色和像素图案之间绘制，向页面中部淡出。迷你状态栏按横向和纵向分别取景，将波纹绘制在吸附栏底色上 |

`[colors]` 下的基础颜色均为必填项，格式为 `"#RRGGBB"`。半径、偏移和间距使用逻辑像素。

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

滑动开关在开启时用 `primary` 绘制轨道，用 `on_primary` 绘制滑块和对勾。关闭时用 `line` 绘制轨道，用 `muted` 绘制滑块和短横。禁用时降低不透明度，用 `ink` 绘制锁形图标。键盘焦点框使用 `accent`。

可在 `[colors]` 中为下表的指标单独配色。每组包含指标色和对应的 `_soft` 标签底色，例如 `disk_write` 与 `disk_write_soft`。省略整组时使用默认配色。

| 可选字段 | 用途 | 默认配色 |
| --- | --- | --- |
| `disk_write` | 本机与远程主机的磁盘写入 | `accent` |
| `network_send` | 本机与远程主机的网络发送 | `primary` |
| `fps` | 帧率页面与吸附栏的 FPS | `primary` |
| `total` | 逻辑核心数和物理内存总量 | `accent` |

## 看板娘素材

`mascot.png` 是一张三列两行的 PNG 图集。宽度为 3 的倍数，高度为 2 的倍数，六格等大。推荐透明背景、统一角色位置，每格留出少量边缘。示例尺寸为 279 × 156 或 1536 × 1024。侧栏按原比例缩放到 93 × 78 的画布，水平居中并底部对齐。高分辨率图集保留两倍纹理细节，适合在启用显示缩放的屏幕上展示。

| 位置 | 左 | 中 | 右 |
| --- | --- | --- | --- |
| 上排 | 悠闲 | 采集异常 | 忙碌 |
| 下排 | 平静 | 超载 | 等待 |

![薄荷像素主题的六格原始表情图集](mint/mascot.png)

每种表情与[台词触发规则](#看板娘文案)相对应。[查看六种表情的显示效果](../docs/images/mascot-moods.png)

「关于」优先使用 `about.png`，省略时使用下排左侧的平静表情。`mascot.png` 和 `about.png` 各自最大 16 MiB，宽高上限均为 4096 像素。菜单图标的尺寸见[菜单图标](#菜单图标)。

### 曳尔沐来电

[曳尔沐来电](elyms/theme.toml) 是以《异环》曳尔沐为原型的同人主题。[六格表情](elyms/mascot.png)和[关于页插画](elyms/about.png)由 ImageGen 绘制。银蓝卷发、粉紫色发卡和虹彩领结参考[角色图鉴中的「副官的定义」](https://mygamewiki.com/gallery/characters/yeermu.html)。听筒、信号格和消息气泡取材于[《异环》官方发布的角色壁纸](https://www.sina.cn/news/detail/5364762017530632.html)。

睁眼表情和关于页插画中，画面左侧的瞳孔是粉色爱心，右侧是白色向上箭头。画面右侧刘海上的粉紫色发卡向上和向右各伸出两个尖角，左下角有白色星号，右下方斜别一枚独立的深紫灰色短夹。发后系深蓝色蝴蝶结。

主窗口背景参考曳尔沐腿部的虹彩纹理。冰蓝、淡紫、浅粉色的细波纹从边缘向内渐隐，上面叠加像素星点。在 `[style]` 中调整 `ripple_colors = ["#52CBEA", "#9092EE", "#DE8CDD"]` 即可改变配色。色值越接近 `colors.page`，波纹越淡。

白色侧栏、卡片和吸附栏使用深蓝文字。标题和读数采用 [Barlow SemiBold](elyms/fonts/OFL.txt)。侧栏标题 ELYMS 旁的[粉紫色发卡](elyms/icons/hairclip.png)与看板娘的发饰一致，边长为 24 逻辑像素，与大写字母等高并垂直居中。信号格和菜单图标使用 `[icons]` 中的 9 × 9 像素图。页面进度条左侧的三格信号标识指标色，四角星标识当前读数。顶部吸附栏使用横条，左右吸附栏使用 240° 圆弧。刻度位于量程的 25%、50%、75% 和 90%。

总览与远程监控沿用同一组颜色。CPU 为蓝色，内存为莓红色，磁盘读取和写入分别为琥珀色和青蓝色，网络接收和发送分别为绿色和紫色。曲线旁的图例同时标明指标名称和当前读数。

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

程序按下表从上到下选择第一个满足条件的台词和表情。位置对应原始图集。

| 台词字段 | 触发条件 | 表情与位置 |
| --- | --- | --- |
| `waiting` | CPU 或内存缺少有效读数 | 等待，下排右 |
| `trouble` | 采集器报告错误 | 采集异常，上排中 |
| `cpu_hot` | CPU 至少 85% | 超载，下排中 |
| `memory_full` | 内存至少 90% | 超载，下排中 |
| `busy` | CPU 至少 50% 或内存至少 75% | 忙碌，上排右 |
| `relaxed` | CPU 低于 15% | 悠闲，上排左 |
| `calm` | 其余情况 | 平静，下排左 |

每条文案为 1 到 256 个字符。气泡显示两行，双引号内用 `\n` 换行，超出时悬停可读全文。`caption` 为单行名牌，`hover` 为悬停提示。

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
| `title.motif_size` | 标题装饰的边长，取 9 到 36 的整数，单位为逻辑像素。设置后与主标题字形垂直居中。省略时按屏幕缩放比例绘制 9 × 9 像素网格 |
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

热力格、磁盘用量和顶部吸附栏采用对应主指标字号的三分之二。左右吸附栏采用 `dock` 主指标字号的 80%，默认尺寸下数值区高度上限为 20 逻辑像素。带投影的像素数字按吸附栏字号的 80% 绘制。分段圆环根据读数的实际宽度调整字号，一位数和两位数较大，三位数按环内空间缩小。空间较小时采用无投影的轮廓字体。数值按可用空间缩放，进程表按字体测量列宽和行高。`nav_size` 和 `bubble_size` 属于全局侧栏，填在 `[fonts]` 中。底部状态栏也使用全局字体。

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

## 窗口图标

在主题根目录放置 `window.ico`，选择主题或点击「重新加载」即可更新 Windows 标题栏、任务栏和托盘图标。该文件应为本地普通 ICO 文件，最大 1 MiB。省略时使用 EXE 内嵌的[程序图标](../docs/images/icon.png)，图案为眨眼的 MINT 和粉色波形。资源管理器中的 EXE 始终使用这一程序标识。

建议使用透明背景和 32 位颜色。程序按窗口缩放比例选择合适的尺寸。随包主题在 16、20、24、28 像素下使用像素画，突出看板娘的轮廓和波形。32 像素及以上显示看板娘和带有白色 Q 的监控条。

下图从左到右依次为薄荷像素的 MINT、曳尔沐来电的曳尔沐、星夜的 LUNA 和蜜桃花园的 MOMO。下排展示各主题在 16 至 32 像素下的效果。

![四套主题的窗口图标](../docs/images/theme-icons.png)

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
background_transparency = 8
border_transparency = 20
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
| `side` | 左右竖条可选 `dial`（默认分段圆环）、`arc`（平滑圆弧）或 `bar`（数值下的横条） |
| `segments` | 分段数 5 到 24，省略时横条根据宽度分段，分段圆环为 10 段 |
| `thickness` | 进度条高度和圆环宽度，整数 2 到 6 |
| `show_icons`、`shadow` | 顶部指标图标和数值投影，默认均开启 |
| `background`、`border`、`track` | 背景、描边、进度底色 |
| `background_transparency`、`border_transparency` | 底色与波纹、外边框各自的透明度，整数 0 到 100。默认 0（完全不透明），100 为完全透明 |
| `text`、`label`、`separator` | 数值、辅助文字与过期读数、分隔线与拖动手柄 |
| `cpu`、`memory`、`gpu`、`vram`、`fps` | 各指标的正常进度色 |

颜色使用 `"#RRGGBB"`，省略时沿用主题配色。默认的高负载和低帧率配色来自 `colors.warm` 与 `colors.error`。可对照 [薄荷像素](mint/theme.toml)、[星夜](luna/theme.toml) 和 [蜜桃花园](momo/theme.toml) 查看三种竖条效果。

「设置 → 迷你状态栏」可分别覆盖这两项透明度，预览使用实时 CPU 读数。选择「跟随主题」并点击「应用并保存」即可恢复主题默认值。读数、图标、进度和展开按钮保持原有颜色与清晰度。

### 进度条阈值渐变

可选的 `[signal]` 配置同时作用于页面和吸附栏。以下为[曳尔沐来电](elyms/theme.toml)的配置。

```toml
[signal]
load = [50, 65, 75, 82, 90, 100]
fps = [60, 50, 40, 35, 30, 0]
colors = ["#D49712", "#EF7718", "#EA492B", "#D41C46", "#940E40"]
```

`load` 是六个严格递增的使用率百分数（0 到 100），`fps` 是六个严格递减的帧率（0 到 255），均填整数。每组第一个值对应指标本色，其余五个值依次对应 `colors` 中的五种颜色。相邻阈值之间连续过渡。例如，使用率为 75% 或帧率为 40 FPS 时，进度末端显示第二种颜色 `#EF7718`。

连续条和平滑圆弧从指标本色渐变至读数对应的颜色，分段条和分段圆环用末端颜色点亮各段。可用内存按剩余比例填充，保持本色。过期读数采用辅助文字色。监控告警由告警页的规则控制。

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
| 预览卡里找不到主题 | 用「打开主题目录」确认当前根目录。检查 `my-sky/theme.toml` 和 `my-sky/mascot.png` 是否直接位于主题文件夹内，再展开「主题包加载问题」查看详情 |
| 重新加载后仍显示原来的样式 | 当前包校验失败时保留上次成功加载的内容。按提示修正配置或素材，保存后再次点击「重新加载」 |
| 保存的主题暂时显示为薄荷像素 | 所选文件夹缺失时保留原 ID，用薄荷像素代替。将文件夹放回原目录后重新加载。外部 `mint` 包缺失时使用程序内置的应急主题 |
| 指定 `--theme` 后启动报错 | 命令行指定的 ID 需要匹配可用主题。核对目录名和大小写，并按启动提示修正包内文件 |
| 字体或图标加载失败 | 在 `fonts/` 或 `icons/` 下放置普通文件，配置里只填文件名。检查扩展名、文件大小和图片尺寸 |
| 某个页面的字号与全局设置不同 | 先查看对应的 `[page_fonts.…]` 表。小工具标签页还会继承 `[page_fonts.tools]` 中的设置 |
