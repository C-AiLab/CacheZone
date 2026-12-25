# Security Policy

## 报告漏洞

如果你发现了安全漏洞，请**不要**在公开 Issue 里提交，而是：

1. 直接发邮件到 `17357984+C-AiLab@user.noreply.gitee.com`
2. 或者通过 Gitee 私信联系 [@C-AiLab](https://gitee.com/C-AiLab)

请在报告里包含：
- 漏洞的详细描述
- 复现步骤
- 影响范围（能造成什么后果）
- 建议的修复方向（可选）

收到报告后会在 72 小时内响应，修复后在 Release Notes 里致谢（如果你愿意具名）。

## 已知安全考量

### 本地文件存储
缓存文件以**明文**保存在 `%APPDATA%/CacheZone/items/` 目录下。CacheZone **不**加密文件内容。

如果你缓存了敏感数据（密码、密钥、私人文档等），任何能读取该目录的程序都能读取你的缓存。

**建议**：
- 不要把敏感文件拖入缓存区
- 离开电脑前用 `Ctrl+Shift+,` 打开设置 → 存储 → 清空全部缓存
- 或者设置"自动清理天数"为 1-3 天，让旧条目自动删除

### 剪贴板交互
取出操作（`Enter` 或拖出）会把文件路径写入系统剪贴板的 `CF_HDROP` 格式。这意味着：
- 任何运行中的程序都能读取剪贴板内容（这是 Windows 的设计，不是 CacheZone 的漏洞）
- 剪贴板历史工具（Win+V、Ditto、Clipy 等）可能会记录文件路径

**建议**：取出敏感文件后，及时用其他内容（任意文本）覆盖剪贴板。

### 全局快捷键
CacheZone 注册了以下全局快捷键，任何运行中的程序都能检测到这些按键被按下：
- `Ctrl+Shift+V`（取出菜单）
- `Ctrl+Shift+C`（缓存剪贴板）
- `Ctrl+Shift+,`（打开设置）
- `Ctrl+Shift+Q`（退出）

但其他程序**无法**通过这些快捷键读取 CacheZone 的缓存内容。

### 单实例锁
通过 `%APPDATA%/CacheZone/cachezone.lock` 文件实现，防止多开。
如果你强制删除该文件，可能出现两个 CacheZone 实例同时运行，导致 SQLite 写入冲突。

### 网络
CacheZone **完全不联网**。所有数据本地存储，没有遥测、没有自动更新检查、没有云端同步。

如果你看到 CacheZone 进程有网络流量，请检查是否被其他程序注入，或者 WebView2 自身的更新检查（CacheZone 用 WebView2 作为前端渲染引擎，WebView2 偶尔会自己更新）。

## 令牌泄露应急

如果你不小心把 Gitee/GitHub 令牌提交到了仓库历史里：

1. **立即在 Gitee 设置里撤销该令牌**（Settings → Personal access tokens → Revoke）
2. 用 `git filter-repo` 或 `BFG Repo-Cleaner` 清理 git 历史
3. 强制推送：`git push origin main --force`
4. 通知所有 clone 过该仓库的人重新 clone

CacheZone 仓库本身**不应该**包含任何令牌。如果你在我们的仓库里发现了令牌，请按上面的流程报告。

## 第三方依赖

CacheZone 依赖以下 Rust crate，它们各自的安全策略由维护方负责：

- `tauri` 2.x — [tauri.app/security](https://tauri.app/security/)
- `rusqlite` — SQLite 的 Rust 绑定
- `windows` (windows-rs) — Win32 API 绑定
- `zip` 2.x — zip 文件读写

定期运行 `cargo audit` 检查已知 CVE。

## 联系方式

- 安全邮件：`17357984+C-AiLab@user.noreply.gitee.com`
- Gitee 主页：[https://gitee.com/C-AiLab](https://gitee.com/C-AiLab)
