# CacheZone

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows-lightgrey.svg)
![Tauri](https://img.shields.io/badge/Tauri-2.x-orange.svg)
![Rust](https://img.shields.io/badge/Rust-stable-red.svg)

隐形拖拽缓存区 — 把文件 / 文本 / 图片拖到屏幕边缘存起来，要的时候按 `Ctrl+Shift+V` 取出。

## 特性

- **完全隐形**：无主窗口、无托盘图标、无任务栏图标；空闲内存 ~20MB，CPU ≈ 0%
- **边缘拖入**：屏幕上/左/右三条 6px 隐形条；拖文件靠近时扩展到 20px 蓝色发光，松手蓝转绿后消失
- **取出菜单**：`Ctrl+Shift+V` 在鼠标右下角弹出列表，键盘上下选择 + Space 多选 + Z 压缩 zip
- **真 OLE 拖出**：按住菜单项直接拖到任意窗口（Explorer/微信/PS/浏览器上传框），通过 `IDataObject` + `IDropSource` + `DoDragDrop` 实现
- **多选 + Zip**：`Space` 多选后 `Enter` 自动打包 zip 取出
- **设置窗口**：`Ctrl+Shift+,` 弹出 6 面板设置（通用 / 边缘 / 热键 / 菜单 / 存储 / 关于）
- **LRU 淘汰**：超容量自动淘汰最旧条目；可配置 N 天自动清理
- **单实例锁**：防止多开
- **零网络**：所有数据本地存储，无遥测、无自动更新、无云端同步

## 快捷键

| 操作 | 默认 | 说明 |
|------|------|------|
| 取出菜单 | `Ctrl+Shift+V` | 鼠标右下角弹出列表，可键盘选 / 鼠标拖出 |
| 缓存剪贴板 | `Ctrl+Shift+C` | 自动检测：文件优先（CF_HDROP）→ 文本 |
| 打开设置 | `Ctrl+Shift+,` | 弹出设置窗口 |
| 退出程序 | `Ctrl+Shift+Q` | 唯一退出途径 |

所有快捷键都可在设置面板的"热键"分类里重新录制。

**取出方式（双轨）**：
- `Enter`（键盘）→ 文件写入剪贴板 CF_HDROP → 目标处 `Ctrl+V` 粘贴
- `Drag`（鼠标）→ 按住菜单项拖到任意窗口（Explorer/微信/PS/浏览器上传框），通过 OLE `DoDragDrop` 实现真拖出，无需 `Ctrl+V`

**存入方式（双轨）**：
- 拖文件到屏幕边缘（上/左/右）→ 蓝→绿视觉反馈 → 自动缓存
- `Ctrl+Shift+C` → 读剪贴板：在 Explorer `Ctrl+C` 复制的文件会优先识别存入；纯文本则作为文本条目存入

## 构建

### 前置要求

- Rust 1.77+（建议最新 stable）
- Node.js 18+
- Windows 10/11 SDK（WebView2 已预装）

### 开发模式

```bash
cd cachezone
npm install
npm run tauri dev
```

### 生产打包

```bash
npm run tauri build
```

产物在 `src-tauri/target/release/bundle/nsis/CacheZone_0.1.0_x64-setup.exe`。

### 单文件 exe（便携）

```bash
cd src-tauri
cargo build --release
# 产物：src-tauri/target/release/cachezone.exe
```

直接双击 exe 即可启动，无需安装。

## 数据位置

```
%APPDATA%/CacheZone/
├── config.json       # 配置文件（首次启动自动生成）
├── cachezone.lock    # 单实例锁
├── index.db          # SQLite 索引
└── items/            # 缓存文件，按 UUID 命名
```

## 工程结构

```
cachezone/
├── package.json
├── src/                      # 前端（原生 HTML/CSS/JS）
│   ├── menu.html             # 取出菜单
│   ├── menu.css / menu.js
│   ├── settings.html         # 设置窗口
│   ├── settings.css / settings.js
│   ├── toast.html            # 瞬时提示
│   ├── toast.css / toast.js
│   └── edge.html             # 边缘条 webview
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    ├── capabilities/default.json
    ├── icons/                # 应用图标
    └── src/
        ├── main.rs           # 入口
        ├── lib.rs            # 装配 + 热键 + 单例锁 + 窗口事件
        ├── config.rs         # 配置加载
        ├── store.rs          # SQLite + LRU + zip
        ├── clipboard_win.rs  # Win32 CF_HDROP / CF_UNICODETEXT
        ├── clipboard_stub.rs # 非 Windows 占位
        ├── edge_windows.rs   # 3 条边缘窗 + 拖入苏醒
        ├── menu_window.rs    # 取出菜单窗口
        ├── settings_window.rs# 设置窗口
        ├── toast.rs          # toast 提示
        └── commands.rs       # Tauri IPC 命令
```

## 已知限制

- **多显示器**：当前仅在主屏创建边缘条；多屏支持待加
- **剪贴板图片缓存**：`Ctrl+Shift+C` 支持文件和文本；图片暂不支持（需要 CF_DIB → PNG 转换），图片走拖入边缘

## 开机自启

设置 → 通用 → "开机自启" 开关（即将支持）。当前手动：

```powershell
# PowerShell 创建 Task Scheduler 任务，登录时静默启动
$action = New-ScheduledTaskAction -Execute "C:\path\to\cachezone.exe"
$trigger = New-ScheduledTaskTrigger -AtLogOn
Register-ScheduledTask -TaskName "CacheZone" -Action $action -Trigger $trigger
```

## 安全

详见 [SECURITY.md](SECURITY.md)。

简短版：
- 缓存文件**明文**存储在 `%APPDATA%/CacheZone/items/`，不要拖入敏感文件
- 取出操作会写系统剪贴板，其他程序可读取（Windows 设计如此）
- CacheZone **完全不联网**，无遥测、无云同步
- 报告安全漏洞请发邮件，不要开公开 Issue

## License

[MIT](LICENSE) © 2026 [C-AiLab](https://gitee.com/C-AiLab)
