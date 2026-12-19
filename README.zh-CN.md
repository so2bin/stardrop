# 星传 StarDrop

> 手机照片，秒落到电脑上。扫码即传，手机零安装。

[![build](https://github.com/so2bin/stardrop/actions/workflows/build.yml/badge.svg)](https://github.com/so2bin/stardrop/actions/workflows/build.yml)
![platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D4)
![tauri](https://img.shields.io/badge/Tauri-2-24C8DB)
![license](https://img.shields.io/badge/license-MIT-green)

[English](README.md) | **简体中文**

## 为什么是浏览器页面，而不是星闪 App

华为星闪（NearLink）的文件互传属于华为生态内的私有能力，**Windows 侧没有面向第三方应用的公开文件传输 SDK / API**。做原生星闪 App 只能覆盖华为手机，还要鸿蒙原生开发与签名，成本高、覆盖面窄。

星传选择「同一局域网 + 手机浏览器页面」：

- iPhone / 安卓 / 鸿蒙通吃，手机**不用装 App**
- 原图直传，不经过任何云服务
- 电脑端一个 Tauri 桌面应用，手机端就是一个二维码
- 如果电脑的星闪以网络适配器形式出现（或手机开热点、USB 网络共享），页面同样直接走那个网络，代码不用改

## 截图

<table>
<tr>
<td><img src="docs/screenshots/app.png" width="760" alt="星传桌面端" /></td>
<td><img src="docs/screenshots/mobile.png" width="250" alt="星传手机端" /></td>
</tr>
</table>

手机连上后，整个右侧「手机连接」侧栏会向右收起，把窗口宽度让给收发列表；点顶栏的手机图标可以重新展开，手机断开约 25 秒后也会自动恢复。

## 功能

- 手机扫码 → 选择照片 / 视频 / 拍照，支持多选、上传进度、原图
- 电脑拖文件进窗口 → 手机页面下载；也可以点「选择文件」
- 手机发文字 / 链接 → 桌面文字卡片，一键复制
- 电脑发文字 / 链接 → 手机文字卡片，一键复制，链接可直接点开
- 大图预览，支持打开、在文件管理器中定位、复制路径
- 收图自动按日期归档：`~/Pictures/星传/YYYY-MM-DD/`（Windows 为 `C:\Users\<你>\Pictures\星传\...`）
- 重名自动加序号，中文 / 空格文件名正常
- **配对码与端口持久化**，重启应用 / 电脑后不用重新扫码
- 手机在线时整个右侧连接侧栏自动收起，断开约 25 秒后自动展开
- 把窗口拖到屏幕右边缘，自动缩成贴边小浮标；悬停展开最近收到的图片 / 文字列表，移开再收起
- 浮标展开后的侧栏里可一键「打开主窗口」，还原完整窗口
- Windows 上单实例运行，重复双击只聚焦已有窗口
- 一键「修复连接」放行 Windows 防火墙

## 快速开始

### 下载

到 [Releases](https://github.com/so2bin/stardrop/releases/latest) 按平台选择：

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows 10/11 x64 | `StarDrop_<version>_x64-setup.exe` | 一键安装器；也提供便携版 `StarDrop-<version>-win-x64.zip`（自包含） |
| macOS 11+（Apple Silicon） | `StarDrop_<version>_aarch64.dmg` | 未签名；首次打开请右键 App →「打开」 |
| Linux x64 | `StarDrop_<version>_amd64.deb` / `.AppImage` | AppImage 需 `chmod +x` 后运行 |

> 构建未签名。Windows 提示「未知发布者」时选择「更多信息 → 仍要运行」；macOS 右键「打开」，或执行 `xattr -dr com.apple.quarantine /Applications/StarDrop.app`。
> 首次启动请允许防火墙提示（Windows），否则手机无法访问。

### 使用

1. 手机连上与电脑相同的 Wi‑Fi（星闪网络、热点、USB 网络共享也可以）
2. 用手机相机 / 浏览器扫描窗口右侧二维码
3. 选照片，自动保存到 `~/Pictures/星传/<日期>/`（Windows 为 `C:\Users\<你>\Pictures\星传\<日期>\`）
4. 电脑要发文件给手机：把文件拖进窗口，手机页面底部点下载
5. 电脑要发文字 / 链接给手机：在「发送到手机」里输入后发送，手机「电脑发来的内容」里点复制
6. 把窗口拖到屏幕右边缘：自动缩成右侧浮标；鼠标移上去展开最近收到的图片 / 文字列表，移开自动收起；列表顶部可「打开主窗口」

配对码和端口保存在：

| 平台 | 路径 |
| --- | --- |
| Windows | `%LOCALAPPDATA%\StarDrop\config.json` |
| macOS | `~/Library/Application Support/StarDrop/config.json` |
| Linux | `~/.config/StarDrop/config.json` |

形如 `{"pin":"1234","port":47823}`。想换配对码或端口，关闭应用后修改此文件再启动。

## 构建

### 依赖

- Windows 10/11 + WebView2 Runtime（Win11 自带，Win10 一般也已安装）
- macOS 11+ 或带 `webkit2gtk-4.1` 的 Linux 桌面
- Rust 1.90+
- Windows：MSVC 工具链（推荐）或 MinGW-w64 GNU 工具链（本项目在 GNU 下也验证过）
- CI 使用官方 Tauri CLI 构建 Windows NSIS 安装器、macOS DMG、Linux `.deb`/AppImage

### 编译

```powershell
cargo build --release --manifest-path src-tauri/Cargo.toml
```

产物在 `src-tauri/target/release/stardrop.exe`。

- **MSVC**：WebView2Loader 静态链接，单个 exe 即可运行
- **MinGW-w64 GNU**：同目录会生成 `WebView2Loader.dll`，运行时必须和 exe 放在一起，否则会报 `0xC0000135`

### 打包

```powershell
pwsh scripts/package.ps1
```

生成 `dist/StarDrop-<version>-win-x64.zip`，内含 exe、图标、使用说明和卸载脚本；GNU 构建会额外包含 `WebView2Loader.dll`。如果 PowerShell 拦截脚本，可以这样运行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/package.ps1
```

### 安装包

使用 [Tauri CLI](https://tauri.app/start/prerequisites/)：

```powershell
npm install -g @tauri-apps/cli@^2
tauri build --bundles nsis          # Windows setup.exe
tauri build --bundles dmg           # macOS .dmg
tauri build --bundles deb,appimage  # Linux .deb / .AppImage
```

CI 会在 `windows-latest`、`macos-latest`、`ubuntu-22.04` 上跑同样的命令：每次 push 都上传 artifact，打 `v*` tag 时自动附加到 GitHub Release。

### 开发说明

前端是原生 HTML/CSS/JS，没有打包器。`ui/` 下的资源在编译期通过 `include_str!` 内嵌进 exe，所以**改完 UI 需要重新 `cargo build`**，不存在热更新。

## 项目结构

```
ui/
  index.html / styles.css / app.js      桌面端界面
  mobile.html / mobile.css / mobile.js 手机端页面（由本地服务在 / 提供）
  qr.js                               二维码生成（byte mode / EC M）
src-tauri/
  src/main.rs                         Tauri 命令、单实例、DPI、WebView2 数据目录
  src/model.rs                        状态、配置持久化、配对码 / 端口
  src/server.rs                       HTTP 服务、上传 / 下载 / 缩略图
  src/util.rs                         时间、文件名、IP、编码
  app.manifest                        PerMonitorV2 DPI 感知
  tauri.conf.json
install/                              安装附带的使用说明与卸载脚本
scripts/                              构建 / 打包脚本
```

## 实现要点

- **HTTP 服务**：`std::net::TcpListener` + 每连接一个线程，手写请求解析、chunked 解码、流式落盘；不依赖 axum/hyper，二进制更小。
- **手机端**：单页 H5，XHR 上传进度、3 并发、失败提示；页面每 5 秒轮询待下载列表，同时作为在线心跳。
- **二维码**：`ui/qr.js` 自实现 QR（byte mode / EC level M / version 1–6），已用 OpenCV 解码验证。
- **缩略图**：`image` crate 解码后生成 520px JPEG，内存缓存。
- **在线状态**：只有手机侧接口（上传 / 文字 / 拉取 outbox）刷新 `last_seen`；桌面自己加载缩略图不会误判。
- **DPI**：自带 `app.manifest` 声明 PerMonitorV2，200% 缩放下窗口不会溢出屏幕。
- **端口**：优先配置端口 → 47823–47852 → 系统临时端口，成功绑定后写回配置。

## HTTP 接口

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/`、`/m.css`、`/m.js` | 手机端页面 |
| GET | `/api/info` | 设备名（无需配对码） |
| GET | `/api/outbox?k=` | 手机拉取待下载列表（同时作为心跳） |
| POST | `/api/upload?name=` | 手机上传，原始 body 流式落盘 |
| POST | `/api/text` | 手机发文字 |
| POST | `/api/outbox/text` | 电脑写入待发送文字（手机轮询 outbox 领取） |
| POST | `/api/outbox?name=` | 桌面浏览器选文件后写入待发送 |
| GET | `/thumb?id=&k=` | 缩略图 |
| GET | `/file?id=&k=` | 原图 / 视频内联 |
| GET | `/download?id=&k=` | 附件下载（RFC 5987 中文文件名） |

配对码校验：query 参数 `k` 或请求头 `X-Key`。

## 安全说明

- 服务只监听局域网，照片不经过任何服务器
- 配对码在二维码 URL 中，相当于局域网口令；请勿把端口转发到公网
- 明文 HTTP，仅建议在可信家庭 / 办公网络使用
- 收到的文件会直接写入磁盘，请只让自己信任的设备扫码

## 已知限制

- Windows / macOS / Linux；macOS / Linux 构建较新、验证较少
- 单实例与「修复连接」防火墙按钮仅 Windows 支持
- macOS / Linux 的打开/定位分别走 Finder 与 `xdg-open`，没有 Windows 资源管理器那样的“选中文件”行为
- HEIC 预览依赖系统解码器，解码失败时显示扩展名占位图，文件仍会正常保存
- 手机浏览器必须与电脑网络互通；访客 Wi‑Fi / AP 隔离会导致打不开
- 没有做断点续传，超大视频建议在稳定 Wi‑Fi 下传输

## 常见问题

### 提示缺少 `WebView2Loader.dll`

说明启动的是 MinGW-w64 GNU 构建，但同目录没有这个 DLL。请改用 Windows 安装器（MSVC，自包含），或把 `WebView2Loader.dll` 和 `StarDrop.exe` 放在一起。Releases 里的 Windows 便携 zip 已经是自包含版本。

## License

[MIT](LICENSE) © 2026 heli (so2bin)
