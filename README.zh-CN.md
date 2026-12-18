[English](README.md) | [Русский](README.ru.md) | [Deutsch](README.de.md) | 简体中文 | [Français](README.fr.md) | [Español](README.es.md) | [Українська](README.uk.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon：将 Wallpaper Engine 动态壁纸应用到整个桌面](.github/screenshots/live-wallpaper.gif)

[![下载](https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#安装)

Rexon 是一款免费的 Linux 桌面环境管理器。在同一个窗口里，它可以安装、切换和移除桌面环境，并为它们应用主题、扩展和动态壁纸——包括你 Steam 库中的 Wallpaper Engine 壁纸。Rexon 也面向 SteamOS（Steam Deck）设计，那里的系统是只读的。

它面向想尝试其他桌面（KDE Plasma、GNOME、Cinnamon、Hyprland 等）或想改变当前桌面外观的用户，而且不需要事先弄清每个桌面的软件包叫什么、配置文件和主题目录放在哪里。

Rexon 使用 Rust 编写，界面基于 Qt 6 / QML（通过 [cxx-qt](https://github.com/KDAB/cxx-qt)）。目前仍处于早期阶段：版本号还是 0.x，主要的开发和测试平台是 Arch Linux / CachyOS。

⭐ 如果 Rexon 对你有用，请在 GitHub 上给它点个星——这能让更多人找到它，也让我知道这份工作有人需要。

![Rexon：应用 MATE 全局主题——整个桌面随之改变外观](.github/screenshots/global-theme.gif)

<details>
<summary>▶ “桌面环境”标签页演示</summary>
<img src=".github/screenshots/desktops.gif" alt="“桌面环境”标签页演示" loading="lazy">
</details>

<details>
<summary>▶ Steam 标签页演示</summary>
<img src=".github/screenshots/steam.gif" alt="Steam 标签页演示" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="桌面环境列表，以及 MATE 的详细信息"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon：MATE 下的全局主题——桌面自带的主题排在前面，并显示真实预览"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="Wallpaper Engine 标签页与动态壁纸库"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="带实时预览的屏幕特效"></td>
    <td><img src=".github/screenshots/conky.png" alt="Conky 小部件目录"></td>
    <td><img src=".github/screenshots/app-style.png" alt="“应用程序风格”部分：Qt 风格，附带实时控件示例"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="登录时播放的 Steam 启动影片"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## 使用指南

所有标签页（“桌面环境”、“外观”、“扩展”、Wallpaper Engine、Steam 和“设置”）的分步指南，提供中文、英文、俄文、德文、法文、西班牙文、乌克兰文、波兰文和巴西葡萄牙文版本：[guide/](guide/README.md)。中文版：[桌面环境](guide/zh-CN/desktops.md) · [外观](guide/zh-CN/appearance.md) · [扩展](guide/zh-CN/extensions.md) · [Wallpaper Engine](guide/zh-CN/wallpaper-engine.md) · [Steam](guide/zh-CN/steam.md) · [设置](guide/zh-CN/settings.md)。

## 功能

**桌面环境**

- 安装、切换和移除桌面环境：KDE Plasma、GNOME、Cinnamon、Xfce、MATE、Budgie、Pantheon、COSMIC、LXQt、Deepin（仅 Treeland 会话，实验性，仅限基于 Arch 的系统）、Hyprland、Sway、niri、River 和 Wayfire。安装时可以选择 X11 或 Wayland 会话。
- 在 Fedora、openSUSE、Debian、Ubuntu 和 Linux Mint 上，桌面通过 PackageKit 安装和移除——也就是“软件中心”所用的同一个服务，进度直接显示在 Rexon 窗口中（在 Fedora 上，以软件包组形式安装的桌面除外）。移除桌面时，其他程序还需要的软件包会保留下来。
- 在 SteamOS（Steam Deck、Steam Machine）上，`/usr` 是只读的，且每次系统更新都会被替换，因此 Rexon 以 `systemd-sysext` 镜像的形式安装桌面，不触碰包管理器。
- 在“裸”合成器（Sway、Hyprland、niri、River、Wayfire）上，Rexon 会顺带装好 polkit 代理，这样输入密码的窗口才能正常弹出；River 还会获得锁屏功能。
- 当前登录的桌面无法被移除，系统启动所必需的组件也无法被移除（参见 [Rexon 如何使用 root 权限](#rexon-如何使用-root-权限)）。
- 登录管理器：安装、启用 SDDM、Plasma Login Manager、GDM、LightDM、LXDM、COSMIC Greeter 等，或在它们之间切换，并且会记录下恢复原状的方法。
- 并排对比各个桌面（内存占用、界面工具包、合成器、默认设置）。
- 检查当前桌面（缺少的软件包、设置），一键修复。
- “发行版风格”：一次性应用一整套外观（目前有 SteamOS 和 Garuda Dr460nized），也可以恢复到原来的样子。缺少的 AUR 组件由 Rexon 自行构建；勾选“同时开启游戏模式”后，还会一并装上 SteamOS 游戏会话。
- 保护你的默认应用（浏览器、终端、查看器）：桌面在切换时经常会把它们重置。默认开启。

**外观**

- 在每个受支持的桌面上提供 KDE Plasma“系统设置”中的外观设置，并写入该桌面自己的设置：全局主题（可整体应用，也可逐项应用；“保存当前外观…”可以把当前外观保存为主题）、带编辑器的配色方案、强调色、“浅色和深色”——按计划切换浅色和深色主题、应用程序风格、窗口装饰和标题栏按钮、字体、支持字体分组的字体管理器、壁纸模糊、事件声音和环境音。
- 如果 GTK 主题带有 GTK 4 版本，它也会应用到 GTK 4 / libadwaita 应用上；主题卡片上显示的是用该主题实际绘制的控件。
- 来自 OpenDesktop / Pling 目录、Cinnamon Spices 和 AUR 的主题，涵盖 GTK、Qt / Kvantum、图标、光标、字体、窗口按钮、动画、KDE Plasma、Cinnamon、MATE 面板布局和 Deepin（AUR 软件包在安装前会显示风险提示）。
- Nemo 和 Caja 动作（文件管理器菜单中的自定义菜单项）、MATE 面板小程序，以及“应用菜单”部分——可放在任何桌面面板上的菜单按钮。现成的 MATE 面板布局会自动安装缺少的小程序。
- Windows 光标（`.cur` / `.ani`）自动转换为 Xcursor。
- 登录界面（SDDM）和开机动画（Plymouth）主题；Rexon 可以安装 SDDM，并把它设为默认登录界面。
- 带预览的 Conky 小部件：可以在屏幕示意图上用鼠标摆放位置，提供调色板、导出为 `.rxn`，并支持 Conky Studio 主题；在 Wayland 下通过 XWayland 运行。小部件的各个部分按内容命名（“时间和系统”、“磁盘和Wi-Fi”）；如果某个部分缺少所需的程序，Rexon 会说出它的名字，并可通过“安装”按钮装上。Rexon 从不运行小部件附带的安装脚本。
- 商店中的描述和评论会在本机直接翻译成界面语言，不使用在线翻译服务；翻译模型按需下载。
- 屏幕特效（扫描线、CRT、VHS、胶片等），带实时预览。在 Hyprland、GNOME 和 Cinnamon 上，Rexon 会把特效应用到整个屏幕；在 KDE Plasma、Pantheon 和 COSMIC 上，则会打开系统自带的黑白滤镜；在其他桌面上，该部分会如实说明合成器在那里允许做什么。
- 桌面设置的备份，以及紧急菜单项“恢复桌面外观”（所有受支持的桌面），用于主题弄坏桌面时恢复。
- GNOME Shell 和 Cinnamon 扩展。

**高清壁纸**

“外观”→“高清壁纸”部分：桌面壁纸图片。

- 两个商店：KDE Store 和 [Wallhaven](https://wallhaven.cc)，在 Arch 上还有 AUR 中的壁纸合集。支持搜索和排序，Wallhaven 还可以按屏幕方向筛选。一键即可下载图片并设为壁纸。
- “全部”：把 KDE Store 和 Wallhaven 合并成一个列表（在 Arch 上还包括 AUR）。为了看清图片来自哪里，Wallhaven 壁纸的角落带有“Wallhaven”标记，AUR 软件包则标有“📦 合集 · 系统软件包 · 需密码”。
- Wallhaven 只提供适合工作场合（SFW）的图片。Wallhaven 只向自己的会员显示图片评论——直接在卡片中登录你的 Wallhaven 账号即可看到。
- 大图预览显示的是壁纸本身，而不是拉伸的缩略图：如果文件是单张图片，Rexon 会下载它并打开原图（例如 4K）。设为壁纸时不会重复下载这个文件。
- AUR 壁纸合集显示的是真实图片。如果壁纸只存在于源码压缩包中（例如 `ubuntu-wallpapers`），会有一个标明下载大小的“显示图片”按钮：Rexon 从压缩包中最多取出六张图片，不安装任何东西。合集卡片的第二帧是由该合集其他壁纸拼成的 2×2 拼图。
- 如果你在 Wine 中安装了 Razer Axon，它的壁纸库会成为本部分的又一个来源。Rexon 只读取它。
- 壁纸播放列表（本部分的“⚙️ 设置”按钮）：视频、网页、Flash、“高清壁纸”中的图片和 Razer Axon 壁纸放在同一个列表中自动轮换。每一行都有缩略图、作品名称和“当前显示”标记；点击缩略图会打开大图预览。Wallpaper Engine 壁纸有自己的播放列表，在 Wallpaper Engine 标签页中。

**扩展**

- Rexon 自己的 `.rxn` 软件包（主题、壁纸包、字体、桌面工具和插件）：可以从文件安装，或直接拖进窗口安装，也可以启用、停用和卸载。还没有安装任何内容时，页面上只有“＋ 从文件安装”按钮，以及如何制作自己的软件包的说明。
- Windows 主题在安装时会被转换为 Linux 可用的格式：主题（`.themepack`、`.deskthemepack`、`.theme`、`.msstyles`）、光标（`.cur`、`.ani`、`.inf`、`.CurXPTheme`）和图标（`.ico`、`.icl`、`.7tsp`）。原始的 Windows 文件——主题及其全部图片、视觉样式、光标和图标——会保存在软件包内，因此等转换器改进后，可以重新转换这些内容，而无需再次下载。
- 如何制作自己的扩展，请看 [`.rxn` 格式参考](docs/rxn-format.md)（英文）：软件包结构、所有类型，以及 Rexon 把它们安装到哪里。

**动态壁纸**

- 视频、网页和场景壁纸，包括你在 Steam 上购买的 Wallpaper Engine 壁纸。它们由 [waywallen](https://github.com/hypengw/waywallen) 引擎渲染，其中 Wallpaper Engine 的场景和网页壁纸由它的插件 [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine) 渲染。
- 壁纸由 [waywallen-display](https://github.com/waywallen/waywallen-display) 显示到桌面上：在 KDE Plasma 中作为壁纸插件，在 X11 桌面（MATE、Cinnamon、Xfce）上通过它自己的 X11 客户端。在 Hyprland、Sway、niri 等 wlroots 类合成器中，壁纸以 layer-shell 图层显示；在 Wayland 下的 GNOME 和 Cinnamon 中，则通过 Shell 扩展显示。
- 在 X11 上，非 Wallpaper Engine 的视频和网页壁纸由 Rexon 自己的壁纸播放器播放。即使上面覆盖着桌面图标，壁纸里的按钮也能点击。
- 任何来源的 waywallen 引擎都可以：软件包内置的、AUR 中的，或 Flathub 中的（`org.waywallen.waywallen`）。
- 通过内置的 [Ruffle](https://ruffle.rs) 播放器支持 Flash（`.swf`）壁纸。
- 把 YouTube 等网站上的视频设为壁纸（可选，需要 `yt-dlp`）。

**Steam**

- 像 Steam Deck 一样，登录后播放启动影片，可从你 Steam 库中的影片里选择；在 Steam 点数商店购买的影片排在最前面，鼠标悬停时卡片会播放对应的影片。
- 把你的 Steam 个人资料背景用作壁纸。
- “个人资料展柜”：Rexon 会把你的图片（PNG、JPG 或动态 GIF）裁切成适合 Steam 个人资料展柜的尺寸，预览资料页的效果，并一步步引导你完成上传。Rexon 本身不会向 Steam 上传任何内容。
- 用于 Steam Big Picture 的“屏幕保护”：最近游戏的美术图和你的截图轮流播放的幻灯片，或弹跳标志。Rexon 会把它放进 Steam 文件夹，由你在 Steam 设置中启用。

**设置**

- Rexon 的界面语言和界面皮肤、系统托盘图标、壁纸库。
- 每个桌面的面板、小程序和键盘快捷键的保存副本（安装或切换桌面之前，Rexon 会自动保存）、默认应用保护开关，以及导入 Windows 主题。

**自动启动**

- “登录时启动”在任何桌面上都有效，包括普通自动启动有时失灵或完全不起作用的合成器（Sway、Hyprland、niri、River、labwc、Wayfire）：Rexon 会在它们的配置文件中添加一行启动命令，并确保程序不会启动两次。Conky 小部件也以同样的方式启动。
- 登录后，Rexon 会检查所有内容是否都恰好只启动了一次，能修复的就修复，其余的会告诉你。不需要任何配置。
- 卸载时，Rexon 会删除自己的自动启动项；Conky 小部件仍会照常启动。

**无障碍**

- 每个按钮、滑块和卡片都有供屏幕阅读器（Orca）读出的名称——软件包和 AppImage 都是如此。
- 焦点框只在使用键盘操作时出现，鼠标点击后不会出现。
- 窗口在 1366×768 和 1280×800 的屏幕上也能完整显示。

**系统安全**

- 在系统更新之前，如果更新会装上一组版本不匹配的 Qt 软件包（这种部分更新会导致登录界面黑屏），Rexon 会发出警告。
- 如果登录界面仍然启动失败，控制台上会显示文字说明，而不是黑屏；`rexon doctor` 会输出同样的报告。

## 支持的系统

| 平台 | 状态 |
|---|---|
| Arch Linux、CachyOS 及其他基于 Arch 的发行版 | 主要平台：在这里开发和测试。参见 [安装](#安装)。 |
| SteamOS（Steam Deck、Steam Machine） | 由于 `/usr` 是只读的，且每次系统更新都会被替换，桌面以 `systemd-sysext` 镜像的形式安装。 |
| Debian testing、Ubuntu 26.04、Fedora 45、openSUSE Tumbleweed | 每次发布都提供现成的软件包；CI 会在干净的容器中安装它们。参见 [安装](#安装)。 |
| Astra Linux CE、ALT Linux、Simply Linux、ROSA、RED OS、Calculate Linux | Rexon 了解这些系统各自的特点，并从它们的软件仓库安装桌面。在 Astra Linux SE 上，封闭软件环境会阻止安装未签名的软件包；关闭它后，标准软件仓库里也只有 Fly，需要添加 Debian 软件仓库。OSnova 的软件仓库是封闭的，因此 Rexon 不会在上面安装桌面。尚未在虚拟机中测试。 |
| Gentoo、Alpine、Void、Solus | Rexon 知道如何在这些系统上安装软件，但这方面测试较少。可以试试 AppImage。 |
| NixOS | Rexon 不会自己安装桌面，而是给出一段 `configuration.nix` 配置片段。 |

所有内容都面向 x86_64 构建。deb、rpm 和 Arch 软件包需要 Qt 6.9 或更高版本；AppImage 自带 Qt，适用于较旧的系统，例如 Debian 13、Ubuntu 24.04 和 Linux Mint 22。

## 安装

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/%E5%85%B6%E4%BB%96%E7%B3%BB%E7%BB%9F-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

按钮指向最新发布页面（Arch 按钮指向 AUR 中的软件包页面）：下载适合你系统的文件，然后在文件所保存的目录中运行命令。Debian、Ubuntu、Fedora 和 openSUSE 的软件包已内置动态壁纸引擎（`waywallen` 和 Open Wallpaper Engine）。在 Arch 上，Rexon 从 AUR 安装，并会连同引擎一起安装，命令见下文。

**下载哪个文件**

| 系统 | 文件 |
|---|---|
| Arch Linux、CachyOS 及其他基于 Arch 的系统（引擎从 AUR 安装，命令见下文） | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 及其官方衍生版（Kubuntu、Xubuntu 等） | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13、Ubuntu 24.04、Linux Mint 22 及其他所有系统 | `Rexon-*-x86_64.AppImage` |
| ARM64（aarch64）电脑（如果该版本提供了适用于你的架构的文件） | `Rexon-*-aarch64.AppImage` |

软件包只适用于它所针对的系统版本：每个包都按该版本的 Qt 构建。因此 Debian testing 的软件包无法安装到 Debian 13 上。

**Debian testing, Ubuntu 26.04**

```sh
sudo apt install ./rexon_*+forky_amd64.deb         # Debian testing
sudo apt install ./rexon_*+ubuntu26.04_amd64.deb   # Ubuntu 26.04
```

**Fedora 45**

```sh
sudo dnf install ./rexon-*.fc45.x86_64.rpm
```

**openSUSE Tumbleweed**

```sh
sudo zypper install --allow-unsigned-rpm ./rexon-*.tw.x86_64.rpm
```

**Arch Linux / CachyOS**：Rexon 已收录于 [AUR](https://aur.archlinux.org/packages/rexon)。AUR 助手（`paru`、`yay` 或其他任意助手）会把它连同引擎一起安装：

```sh
paru -S rexon
```

如果你在 Arch 上使用 Rexon，请为 [AUR 软件包](https://aur.archlinux.org/packages/rexon) 投票——正是靠票数，它才能进入 Chaotic-AUR 这类预编译仓库。

也可以安装发布页面中的文件，此时需要单独从 AUR 安装引擎：

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

如果你已安装 `waywallen-bin`，Rexon 可以配合它工作，但 AUR 中的 `rexon` 和 `open-wallpaper-engine` 无法与它一起安装：它们要求带版本号的 `waywallen`，而 `waywallen-bin` 没有声明版本号。这种情况下，请把 `waywallen-bin` 换成 `waywallen`。在 Plasma 上，Rexon 会自行安装壁纸插件 `plasma-wallpaper-waywallen`。`main` 分支上的最新代码对应 `rexon-git` 软件包，参见 [从源码构建](#从源码构建)。

**其他系统：AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

要更新 AppImage，请使用 AppImageUpdate 或 Gear Lever。屏幕阅读器（例如 Orca）在软件包和 AppImage 中都能正常工作。

**校验文件。** 每个版本附带一个涵盖所有文件的 `SHA256SUMS`；把它下载到同一目录，然后运行 `sha256sum -c SHA256SUMS --ignore-missing`，每个已下载的文件都应显示 `OK`。发布标签使用密钥 `B4505C7C7841ECC12D7A0E9D0083083C32159A72` 签名。

## 从源码构建

在 Arch Linux / CachyOS 上安装构建依赖（列表与 [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD) 中的 `makedepends` 和 `depends` 一致）：

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

Java 只在构建时需要：Flash 播放器用它来编译自己的 ActionScript 类。

然后开始构建。所有 cargo 命令都要在 `rust/` 目录下运行：

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # 核心 + 窗口 + 窗口的 QML 库（release）
cargo build-splash    # 登录启动影片播放器（特意单独构建）
cargo test-core       # 核心测试，不需要 Qt
```

> **不要直接使用 `cargo build --release`。** 工作区设置了 `default-members = ["rexon-core"]`，这样核心测试就不需要 Qt，因此直接运行 `cargo build` 只会构建核心部分。上面的别名定义在 [`rust/.cargo/config.toml`](rust/.cargo/config.toml) 中（`cargo --list` 可以列出它们），并且只有在 `rust/` 目录下运行 cargo 时才生效。

Wallpaper Engine 标签页还需要三个用 CMake 构建的 QML 插件。`tools/` 中的脚本会把它们放到 `~/.local/share/rexon/qml_modules`：

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # 需要 lito >= 0.8.11、clang、lld（AUR：lito 或 lito-bin）
```

Arch Linux / CachyOS 的发布软件包也可以自己构建：[`packaging/rexon/`](packaging/rexon/) 从带签名的发布标签构建，`makepkg` 会用上面的密钥校验其签名。导入一次密钥，然后构建（`lito` 只在构建时需要）：

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

没有 AUR 助手时，用同样的方式逐个构建这三个包，`waywallen` 要先于 `open-wallpaper-engine`：`git clone https://aur.archlinux.org/<名称>.git && cd <名称> && makepkg -si`。

如果想一次性得到全部内容（插件、特权辅助程序及其 polkit 策略），最好直接构建软件包（同样需要上面的引擎软件包）：

```sh
cd packaging/aur
makepkg -si
```

## 运行

从源码目录运行：

```sh
rust/target/release/rexon-main-window
```

通过软件包安装后，命令是 `rexon`。常用选项：

- `rexon --tray`：只在系统托盘中启动，不打开窗口；
- `rexon --page=<name>`：打开指定页面；
- `rexon doctor`：输出关于登录界面和会话的报告，不需要 Qt（在文字控制台中很有用）。

要以其他语言运行 Rexon，可以设置 `LANGUAGE`，例如 `LANGUAGE=de rust/target/release/rexon-main-window`，也可以在“设置”中选择语言。

从源码目录运行时没有安装特权辅助程序，因此系统更改会退回到直接使用 `pkexec`，每次都会要求输入密码。

## Rexon 如何使用 root 权限

Rexon 本身始终以你的用户身份运行。所有需要 root 的操作都交给一小组辅助程序完成：它们通过 `pkexec` 在具名的 polkit 动作下启动，并且只执行一份封闭清单中的操作。本节准确说明这些辅助程序是什么，以及它们会拒绝做什么。

例外是 Fedora、openSUSE、Debian、Ubuntu 和 Linux Mint：如果系统中运行着 PackageKit 服务，桌面、Shell 和登录管理器就由它来安装和移除，密码由 polkit 按 PackageKit 自己的动作询问，而不是由 Rexon 的辅助程序询问。Rexon 会先在不需要密码的情况下试运行一次操作；如果它会删除其他软件包，Rexon 会在要求输入密码之前就拒绝执行。PackageKit 无法安装 Fedora 的软件包组（例如 `@kde-desktop-environment`），这类桌面仍按原来的方式经由辅助程序安装。

### 会话辅助程序：每个窗口只需输入一次密码

`rexon-priv-helper`（polkit 动作 `org.rexon.session`）是主要途径。

- 第一次执行需要 root 的操作时，Rexon 会用 `pkexec` 启动一次辅助程序。策略是 `auth_admin`，**不带** “keep”：polkit 不会记住密码。不过辅助程序本身会在窗口打开期间一直运行，所以每个窗口会话只需输入一次密码，而不是每次操作都输入。
- 在它运行期间，“设置”和托盘菜单中会显示“在关闭窗口前，Rexon 可以更改系统”，并带有 **“立即撤销”** 按钮。
- 修改系统的权限会在以下情况下结束：
  1. Rexon 窗口被关闭（包括最小化到托盘），或 Rexon 退出；
  2. 15 分钟内没有任何特权操作；
  3. 屏幕被锁定（通过 `loginctl` 检查）；
  4. 计算机进入睡眠。

  正在进行的操作会执行完毕；新的操作会被拒绝，下一次操作会再次要求输入密码。
- 窗口通过一对私有套接字与辅助程序通信。辅助程序会检查另一端是否就是确认密码的那个用户（`PKEXEC_UID`）；如果辅助程序的文件或所在目录可被 root 以外的任何人写入，窗口会拒绝启动它。
- 窗口发送的是 **操作，而不是命令**：例如“从桌面表中安装这些软件包”或“把这个主题目录放进登录界面主题目录”。命令由辅助程序根据编译进它自身二进制文件的表自行构造。任何参数都不能以 `-` 开头，也不能包含 shell 语法；来自你主目录的文件以已打开的文件描述符传递，绝不会以路径的形式交给 root 去打开。目标目录是辅助程序中的常量。
- 辅助程序的构建版本必须与窗口一致；更新之后，Rexon 会请你重启它，而不是与不同版本的辅助程序通信。
- 如果辅助程序拒绝了某个操作，就什么也不会做，Rexon **不会** 改用直接的 `pkexec` 重试。
- 每个操作都会记录到系统日志中（`journalctl -t rexon-priv-helper`）。

### 旧的专用辅助程序

有些操作目前还不由会话辅助程序处理（例如 Gentoo overlay、重置 Plasma 分支版本、重置 Plymouth 或 SDDM 主题）。它们经由四个旧的辅助程序完成，每个都有自己的 polkit 动作，策略为 `auth_admin_keep`（polkit 会为该 Rexon 进程记住密码几分钟）：

| 辅助程序 | 动作 | 用途 |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | 从 Rexon 的表中安装桌面 |
| `rexon-pkg-helper` | `org.rexon.pkg` | 包管理器操作 |
| `rexon-stage-helper` | `org.rexon.stage` | 把主题目录复制到 `/usr/share` |
| `rexon-system-helper` | `org.rexon.system-install` | 登录界面和开机动画主题 |

它们使用与会话辅助程序相同的允许清单和相同的“永不删除”清单。软件包会把它们安装到 `/usr/lib`；策略文件放在 `/usr/share/polkit-1/actions/`。

**可选：完全免密码。** 首次运行向导会提供一条 polkit 规则（`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`），允许处于活动本地会话中的管理员无需密码即可安装 Rexon 列表中的桌面。它 **默认关闭**，只覆盖 `org.rexon.de-install`，软件包也永远不会安装它。登录界面和开机主题以及其他任何软件仍会要求输入密码。会话动作 `org.rexon.session` 永远不属于这条规则。

### 可以安装什么

软件包只会从 Rexon 内置的表中安装：桌面及其组件、登录管理器、视频壁纸依赖、Shell、Conky、MATE 面板组件、图标和光标主题，以及“发行版风格”套装。窗口只给出表的名称；辅助程序会对照自己的那份表检查每一个软件包名。

**AUR 软件包永远不会被自动安装。** 每次 AUR 构建都由你自己发起，以你的用户身份通过 `paru` 或 `yay` 运行。在 Rexon 内部，它们调用的 `sudo` 会被替换为 `rexon-sudo-shim`；它自身没有任何权限，只是把 `pacman` 调用转交给会话辅助程序。辅助程序只安装官方仓库中存在的构建依赖，以及你要求构建的软件包（软件包名从每个构建出的软件包中读取）。

Rexon 从不以 root 身份运行第三方安装脚本。有些主题作者附带的 `install.sh` 会被忽略。Rexon 唯一会运行的第三方脚本，是 `desktop-tool` 和 `plugin` 类型的 `.rxn` 扩展包中的安装和卸载脚本，而且它们以你的用户身份运行。

### 永远不会删除的内容

- **你当前登录的桌面。** 窗口中的按钮是禁用的，辅助程序也会拒绝。
- **启动和管理系统所需的一切**：内核及其头文件、固件和微码、引导加载程序（GRUB、systemd-boot、Limine）、initramfs 生成器（mkinitcpio、dracut、booster）、DKMS 模块、显卡驱动（NVIDIA、Mesa、Vulkan、`xf86-video-*`）、`glibc`、`systemd`、`dbus`、`bash`、`coreutils`、包管理器、`sudo`、`polkit`、`openssl`，以及 Rexon 本身。
- 移除桌面时，只有在系统中没有其他软件还需要其依赖时，这些依赖才会被删除。
- 自带二进制代码的登录界面或开机动画主题（例如指向自己 `.so` 模块的 Plymouth 主题）会在要求输入密码之前就被拒绝。
- 在只读系统上，Rexon 不会触碰包管理器。在 SteamOS 上，桌面会被构建为 `/home/.rexon/sysext` 下的 `systemd-sysext` 镜像；由于 `/usr` 是只读的，相应的辅助程序放在 `/var/lib/rexon/bin`。

### 撤销与恢复

- **切换登录管理器：** 如果启用新的登录管理器失败，会恢复之前的那个。Rexon 还会记下一条命令，方便你在文字控制台中恢复之前的登录管理器。
- **登录界面故障：** 只要安装了 Rexon，每个登录管理器都会带有一个 systemd `OnFailure=` 附加配置（`rexon-login-rescue`），在控制台上显示纯文字说明，而不是黑屏。
- **外观：** Rexon 所做的更改可以通过“还原”按钮撤销。任何桌面的面板布局、小程序和键盘快捷键都可以在“桌面环境”→“工具”（“保存面板” / “恢复面板”）以及“设置”→“面板保护”中保存和恢复。每个受支持的桌面都有一个紧急菜单项“恢复桌面外观”（`rexon --recover`），即使 Rexon 窗口无法启动也能使用。
- **“发行版风格”套装** 会记住它们改动了什么，并且可以还原。
- **登录界面和开机动画** 主题可以重置为发行版默认值。
- **Plasma 的主题分支版本**（例如 AeroThemePlasma）可以替换回官方软件包；如果某次 Plasma 更新把它们弄坏了，Rexon 可以让你在不加载它们的情况下登录一次。

卸载 Rexon 软件包会一并删除它的辅助程序、策略和登录救援单元（它们都是属于该软件包的文件）。

## 问与答

### 多个桌面环境会不会互相干扰？为什么不用容器？

Rexon 通过发行版自带的包管理器（pacman、apt、dnf、zypper 或 PackageKit），
以发行版软件仓库中的普通软件包安装桌面环境，方式与发行版本身完全一致。容器不适合
桌面环境：桌面需要登录界面、显卡驱动、systemd 服务、polkit、声音和网络，而在容器里
这些要么工作不正常，要么根本无法工作。此外，每个桌面还会各自带一份 Qt 或 GTK。

例外是 SteamOS：那里的 `/usr` 是只读的，并且每次系统更新都会被替换，因此桌面环境
会构建为 `systemd-sysext` 镜像。

### 如果 Qt 或 GTK 更新了，而另一个桌面需要旧版本，会怎样？

同一个软件仓库内不会出现这种情况：所有软件包都基于同一版本的 Qt 和 GTK 构建。
Qt 变化时，发行版会重新构建 KDE Plasma、LXQt 等并一起发布。

真正会出问题的是只更新了一半的情况：例如 `qt6-base` 已是新版，而
`qt6-declarative` 仍是旧版，登录界面变成黑屏。在基于 Arch 的系统上，Rexon 会在
更新前检查这一点：如果软件包组（Qt 模块、Plasma）的版本会不一致，它会发出警告，
并可从 pacman 缓存中恢复整组软件包。来自 AUR 的 Plasma 主题分支（例如
AeroThemePlasma）在 Plasma 更新后损坏时，可以通过 Rexon 重新构建。

### 删除 GNOME 会不会弄坏我的 XFCE？

不会。删除桌面环境时，Rexon：

- 不允许删除您正在使用的桌面环境及其软件包；
- 跳过系统运行所需的一切以及共用的登录管理器（例如 Cinnamon 和 Xfce 共用的
  `lightdm`）；
- 保留被删除桌面之外仍有程序需要的每个软件包及其依赖，因此 GTK 和 XFCE 的库都会
  保留；
- 列出因其他桌面需要而被跳过的内容。如果全部都是共用的，Rexon 不会删除任何东西。

详见[永远不会删除的内容](#永远不会删除的内容)。

### 想试用另一个桌面环境，需要重装系统吗？

不需要。新桌面会安装在当前桌面旁边，登录界面会多出一个会话，切换时 Rexon 会保留
您的默认应用。不喜欢的桌面可以在 **桌面环境** 标签页中用按钮删除。

## 翻译

界面使用 GNU gettext 翻译：Rust 代码和 QML 页面共用一个翻译目录。模板是 [`po/rexon.pot`](po/rexon.pot)，每种语言对应 [`po/`](po/) 中的一个文件。基础语言是英语，目前已有俄语、德语、简体中文、法语、西班牙语、乌克兰语、波兰语和巴西葡萄牙语翻译。要添加新语言，请参阅 [`po/README.md`](po/README.md)，无需修改代码。

## 致谢

Rexon 的动态壁纸建立在他人的工作之上：

- **[waywallen](https://github.com/hypengw/waywallen)**，作者 hypengw，MIT 许可证。壁纸引擎（一个独立的守护进程）；Rexon 软件包依赖 `waywallen` 软件包，内置引擎的构建版本附带其未经修改的官方发布版本。Wallpaper Engine 标签页使用 waywallen 的 QML 界面，并带有少量补丁，存放在 `data/qt_wallpaper_engine/qml_ui/waywallen/patches/`。
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)**，GPL-2.0-only。渲染场景和网页壁纸的 waywallen 插件。它作为由 waywallen 守护进程启动的独立进程运行，Rexon 不与它链接。Rexon 软件包依赖 `open-wallpaper-engine` 软件包；内置引擎的构建版本附带其未经修改的官方发布版本及完整源代码。
- **[waywallen-display](https://github.com/waywallen/waywallen-display)**：KDE Plasma 壁纸插件，未经修改随附。
- **[Ruffle](https://github.com/ruffle-rs/ruffle)**（MIT / Apache-2.0）：Flash 壁纸；**[QmlMaterial](https://github.com/hypengw/QmlMaterial)** 和 **[QExtra](https://github.com/hypengw/QExtra)**（MIT）：壁纸页面的 QML 插件；**[Mozilla Translations](https://github.com/mozilla/translations)** 模型配合 `fxtranslate` crate（MPL-2.0）：离线翻译壁纸描述；**mpv**：启动影片播放器。

程序内也有同样的致谢，并附有作者姓名：菜单 ☰ →“关于”。

第三方组件的完整列表、它们的许可证以及所做的修改，请见 [`NOTICE`](NOTICE) 文件。

Rexon 与 Wallpaper Engine、其开发者或 Valve 没有任何关联，也未获得其认可或赞助。“Steam”、“Steam Deck”和“SteamOS”是 Valve Corporation 的商标；其他所有产品名称归其各自所有者所有。

## 许可证

Rexon 采用 [Apache License 2.0](LICENSE) 许可证。Copyright 2026 Wehrwolfmann。

第三方组件保留各自的许可证（参见 [`NOTICE`](NOTICE)）；其中列出的 GPL 组件是与 Rexon 一同分发的独立程序，不受 Apache License 约束。

“Rexon”及 Rexon 标志是 Wehrwolfmann 的商标；本许可证不授予使用它们的权利（Apache License 2.0 第 6 条）。

## 参与贡献与安全

构建、测试和翻译相关内容请参阅 [CONTRIBUTING.md](CONTRIBUTING.md)；如需私下报告安全漏洞，请参阅 [SECURITY.md](SECURITY.md)。
