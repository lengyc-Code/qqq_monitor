<p align="center">
  <img src="docs/images/icon.png" width="88" alt="QQQ Monitor application icon">
</p>

<h1 align="center">QQQ Monitor</h1>

<p align="center">
  <strong>Real-time performance monitoring and process management for Windows</strong><br>
  Track CPU, memory, GPU and FPS at the edge of your screen. Manage Windows and WSL processes, monitor Linux hosts over SSH and get alerts when resources run low.
</p>

<p align="center">
  <b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

**[Download for Windows x64](https://github.com/lengyc-Code/qqq_monitor/releases)** · [Quick start](#quick-start) · [Mini bar and FPS](#mini-bar-and-fps) · [Remote hosts](#remote-hosts) · [Alerts](#alerts) · [Tools](#tools) · [Themes](#themes-and-settings) · [Build from source](#build-from-source)

![Overview with CPU, memory, disk activity and network traffic over time](docs/images/overview.en.png)

*Mint Pixel theme with 60 seconds of sample data.*

## Quick start

1. On [Releases](https://github.com/lengyc-Code/qqq_monitor/releases), choose the ZIP ending in `x86_64-pc-windows-msvc.zip`. The app requires Windows x64 and a DirectX 12 graphics adapter.
2. Extract the entire archive and run `qqq_monitor.exe`. Keep the `themes` folder beside the executable to use all four bundled themes.
3. Select a card on **Overview** to open its detail page. Switch between **60 seconds, 5 minutes and 15 minutes** of history in the upper right. The default sampling interval is one second.

| What do you want to check? | Where to look |
| --- | --- |
| Which app is slowing down my PC? | Sort **Processes** by CPU or memory. Switch between Windows and running WSL distributions, or search by name, PID, user or command line. |
| Why does the PC stutter when total CPU usage is low? | Check the busiest core on **CPU**. Select a logical core in the heat map to see its history, then check available RAM on **Memory**. |
| What is the GPU doing? | Choose a graphics card on **GPU**. Select a 3D, copy or video engine to see its history alongside dedicated and shared memory use. Overall utilization follows the busiest engine. |
| Which disk is busy? Which volume is almost full? | **Disk** shows read and write rates per physical disk and free and total space per local volume. |
| How much traffic went through the VPN? | Select an adapter on **Network** to see live transfer rates and session totals. VPN and physical interfaces have separate counters. |

<details>
<summary>Process actions and missing readings</summary>

Select a process and use the toolbar or context menu to change its priority or end it. `Delete` opens the same confirmation dialog. Windows actions use your account permissions. WSL actions run as root and include a force-end option.

While **Processes** is open, Windows refreshes every second and WSL every two seconds. Viewing a distribution's processes keeps it running. The memory column shows the private working set on Windows and the resident set on WSL.

Gaps in a chart indicate interrupted sampling. Stale readings show their age. The status section in **Settings** shows collector diagnostics and history memory use, and lets you refresh the device list.

</details>

## Mini bar and FPS

Drag the window to the **top, left or right** edge of a screen, or use the docking buttons in the status bar. The always-on-top mini bar shows CPU, RAM, GPU and video memory usage. It follows the card selected on **GPU**.

![Top mini bar in the Mint Pixel theme](docs/images/dock-top.en.png)

- Turn on **Frame monitoring** in **Frames**, then switch to your game. The bar adds FPS. The page charts frame rate and shows mean and longest frame times. Switching back to QQQ Monitor keeps the last app selected.
- **Drag the body of the bar** to move it along an edge. Double-click to restore the window. **Drag either end or the inward-facing border** to resize the bar, or drag an inward-facing corner to change both dimensions. Each edge remembers its own position and size. The bar fits the available desktop space when the resolution or display scaling changes.
- Set background and border transparency separately in **Settings → Mini bar**, then choose **Apply & save**. [See the Elyms Calling side bar](docs/images/dock-right.en.png)
- Minimizing sends the app to the **system tray** by default. Click its icon to restore the window. If you enable launch at sign-in, the app starts in the tray by default. Exit while docked to reopen as a mini bar on the next normal launch.

<details>
<summary>Frame monitoring permissions, compatibility and full-screen input</summary>

Frame monitoring is off by default. If access is denied, choose **Restart as administrator** or join the Windows `Performance Log Users` group and sign in again.

QQQ Monitor reads DXGI and Direct3D 9 presentation events through Event Tracing for Windows. Frame time is the interval between consecutive presentations. Vulkan and OpenGL coverage depends on whether the driver presents through DXGI.

When the foreground app is full screen on the same monitor, clicks pass through the mini bar. Return to a windowed app to move or expand the bar.

</details>

## Remote hosts

Use **Remote** to monitor Linux hosts over SSH. You can save up to 64 hosts. Sampling continues while you browse other pages. Review CPU, memory, disk and network history alongside load averages, swap use and file system capacity.

1. Choose **Add host** and enter the address, port and user, or select **Import from SSH config** to read `~/.ssh/config`.
2. Choose a password, private key file or SSH agent. For an unfamiliar host key, verify its fingerprint with the host administrator before trusting it. Verify any changed key again.
3. Pick a host, disk and adapter. The remote collector uses `sh`, `cat`, `df` and `/proc`, so the host needs no monitoring agent. Network interruptions trigger automatic reconnection.

<details>
<summary>See Remote in the Luna Night theme (sample data)</summary>

![Resource history and device details for a sample Linux host](docs/images/remote.en.png)

</details>

## Alerts

To catch sustained memory pressure, choose **Alerts → Add alert** and set **physical memory usage above 90% for 30 seconds**. Use **Send test notification** to check that Windows displays the notification.

- Create rules for local or remote devices. Other useful metrics include free space on a volume, network throughput and foreground FPS.
- Choose an upper or lower threshold. A rule fires when valid readings stay outside the limit for the chosen duration and clears after the same time back in range. Each rule sends at most one notification per minute.
- Alerts remain active in the tray and mini bar. Click a notification to open the window, or the alert count in the status bar to inspect active rules.

## Tools

| Tool | Shortcut or location | How to use it |
| --- | --- | --- |
| Screenshots | `Ctrl+Alt+A` | Drag to select a region, click for an entire monitor or press `Esc` to cancel. Captures go to the clipboard and a PNG file. The latest 20 are kept by default. |
| Notes | `Ctrl+Alt+N` | Open an always-on-top Markdown note. Use `Ctrl+N` for a new note, `Ctrl+E` to toggle preview and `Ctrl+S` to save. Check off tasks in the preview. |
| Clipboard | Tools → Clipboard | History is off by default. Enable it to keep the latest 50 entries until you exit. Click an entry to copy text, an image or a file list again. |
| Commands | Tools → Commands → New command | Assign a working directory and global shortcut to Windows PowerShell commands. Run them in sequence in one session or in parallel in separate sessions. |

<details>
<summary>Shortcuts, saved files and command sessions</summary>

- Record a new shortcut in the corresponding tool. Screenshot, note and command shortcuts also work in the tray and mini bar.
- Starting a screenshot from **Tools** hides the main window first. The shortcut and tray menu capture the screen as it appears. Keep 10, 20, 50 or 100 screenshots.
- Each note autosaves to a Markdown file. Clearing a note removes its file.
- Enabling history adds the current clipboard contents. Keep 20, 50, 100 or 200 entries, with a combined image limit of 256 MiB. The app skips content marked as private.
- Save up to 32 quick commands, each with up to 32 lines and 8,000 UTF-8 bytes. Commands can open a PowerShell window or run in the background. Stopping a command ends all its sessions and their child processes. Exiting QQQ Monitor leaves running sessions open.

</details>

## Themes and settings

Choose a theme or switch between English, Simplified Chinese and Japanese in **Settings → Appearance & language**. Both choices take effect and save immediately. The language follows Windows by default. For sampling, choose 0.5, 1 or 2 seconds and select **Apply & save**.

<p align="center">
  <img src="docs/images/theme-icons.png" width="480" alt="Window icons from left to right for Mint Pixel, Elyms Calling, Luna Night and Momo Bloom">
</p>

| Theme | Appearance |
| --- | --- |
| [Mint Pixel](themes/mint/theme.toml) (default) | Pale mint panels, pixel digits and segmented gauges |
| [Elyms Calling](themes/elyms/theme.toml) | White panels, gradient bars and star markers |
| [Luna Night](themes/luna/theme.toml) | Deep blue backgrounds, cyan and violet charts, arc gauges |
| [Momo Bloom](themes/momo/theme.toml) | Cream panels, flowers and horizontal gauges |

The sidebar mascot [changes expression](docs/images/mascot-moods.png) with system load and collection status. The title bar, taskbar and tray follow the theme. In File Explorer, the executable’s icon shows MINT winking above a pink waveform. Follow the [theme guide](themes/README.md) to customize a pack, then select **Reload** to preview it.

In **Settings**, **Frames**, **Alerts** and **Tools**, click a switch or its label, drag the thumb, or focus it with `Tab` and press the space bar. A check mark means on, a dash means off and a lock means the option is unavailable.

<details>
<summary>Where settings and data are stored</summary>

| Data | Location |
| --- | --- |
| Settings, alert rules and quick commands | `%APPDATA%\qqq_monitor\config\config.toml` |
| Screenshots and notes | `%LOCALAPPDATA%\qqq_monitor\data\screenshots` and `%LOCALAPPDATA%\qqq_monitor\data\notes` |
| Logs | `%LOCALAPPDATA%\qqq_monitor\data\logs`, rotated daily with up to seven files |
| SSH passwords and key passphrases | Windows Credential Manager under `qqq_monitor/ssh/<host ID>` |
| Notification shortcut | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\QQQ Monitor.lnk`, created or updated when opening Alerts or sending a notification |
| Metric and clipboard history | In memory until the app exits |

</details>

## Command line

Open PowerShell in the extracted folder and try one of these commands. Normally, launching the same executable again brings the running instance to the front.

```powershell
.\qqq_monitor.exe --page gpu
.\qqq_monitor.exe --dock right --theme elyms
.\qqq_monitor.exe --lang en --page overview --capture "$PWD\overview.png"
```

<details>
<summary>All startup options</summary>

| Option | Effect |
| --- | --- |
| `--page PAGE` | Open `overview`, `cpu`, `memory`, `gpu`, `frames`, `disk`, `network`, `processes`, `remote`, `alerts`, `tools` or `settings`. |
| `--dock EDGE` | Start docked at `top`, `left` or `right`. |
| `--theme ID`, `--themes-dir PATH` | Select a theme by folder name or specify the root directory for theme packs. |
| `--lang LANG` | Choose `zh-CN`, `en` or `ja`. |
| `--capture PATH` | Save the app window as a PNG after about eight seconds and exit. The destination folder must exist. |
| `--smoke-test` | Check local collectors and the Windows process list. Exit code 0 indicates success. |
| `--autostart`, `--replace` | Start with sign-in preferences or wait for the current instance to exit before relaunching. |
| `--help` | Print the available options. |

</details>

## Build from source

Install Rust 1.99 or later with the `x86_64-pc-windows-msvc` target, Visual Studio C++ Build Tools and the Windows SDK. Run `cargo run --locked --release` from the repository root. The executable is at `target\release\qqq_monitor.exe`.

<details>
<summary>Development checks and release packaging</summary>

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --release
cargo run --release -- --smoke-test
.\scripts\release.ps1 -PackageOnly
```

The optional `cargo test -p qqq-platform-windows -- --ignored` checks process actions in a running WSL distribution and sends a real desktop notification.

`-PackageOnly` runs checks and writes the portable ZIP under `target\dist`. To publish, pass `-NotesFile PATH` with Markdown release notes. Add `-Draft` for a draft release. Publishing requires a signed-in GitHub CLI and a clean `main` branch that includes all commits from `origin/main`. The script uses the version in `Cargo.toml`, pushes the branch and tag, and uploads the release files.

</details>

The following technical guides are in Simplified Chinese.

- [Technical overview](docs/TECHNICAL_PLAN.md) covers metric definitions, defaults, UI behavior and performance targets.
- [Architecture](docs/ARCHITECTURE.md) describes the Rust workspace, collectors, history storage and extension points.
- [Implementation and verification](docs/IMPLEMENTATION_PLAN.md) lists runtime tests, Windows integration checks and release criteria.

The code uses the [MIT License](LICENSE). The bundled [Noto Sans CJK SC](crates/qqq-ui/assets/fonts/LICENSE.txt) and [Barlow SemiBold](themes/elyms/fonts/OFL.txt) fonts use the SIL Open Font License.
