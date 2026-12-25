# 贡献指南

感谢你考虑为 CacheZone 贡献代码！这份指南帮你快速上手。

## 开发环境准备

### 必需

- **Rust** 1.77+（建议最新 stable）：`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js** 18+（建议 LTS）：用于 Tauri CLI
- **Windows 10/11 SDK**：CacheZone 是 Windows 专用，WebView2 已预装

### 推荐

- **VS Code** + rust-analyzer 插件
- **cargo-watch**：自动重编译 `cargo install cargo-watch`

### 克隆并运行

```bash
git clone https://gitee.com/C-AiLab/cache-zone.git
cd cache-zone
npm install
npm run tauri dev
```

首次编译需要下载 ~400 个 crate，约 10-15 分钟。后续增量编译 < 30 秒。

## 项目结构速览

```
src/                # 前端（原生 HTML/CSS/JS，无框架）
src-tauri/src/      # Rust 后端
  lib.rs            # 应用入口、热键、窗口事件
  config.rs         # 配置加载/保存
  store.rs          # SQLite + LRU + zip
  edge_windows.rs   # 边缘隐形窗 + 拖入反馈
  menu_window.rs    # 取出菜单窗口
  settings_window.rs# 设置窗口
  toast.rs          # 瞬时提示
  clipboard_win.rs  # Win32 CF_HDROP / CF_UNICODETEXT
  ole_drag.rs       # 真 OLE 拖出（IDataObject + IDropSource + DoDragDrop）
  commands.rs       # Tauri IPC 命令
```

## 贡献流程

### 1. 找一个 Issue 或开新 Issue

- 在 [Issues](https://gitee.com/C-AiLab/cache-zone/issues) 里找标记为 `bug` / `enhancement` / `help wanted` 的未认领 Issue
- 评论认领（"我来做这个"），避免重复劳动
- 没有合适 Issue？自己开一个描述你想做的功能

### 2. Fork + 分支

```bash
# Fork 仓库到自己的空间，然后：
git clone https://gitee.com/YOUR_USERNAME/cache-zone.git
cd cache-zone
git remote add upstream https://gitee.com/C-AiLab/cache-zone.git
git checkout -b feat/your-feature     # 或 fix/your-bugfix
```

**分支命名规范**：
- `feat/xxx` — 新功能
- `fix/xxx` — Bug 修复
- `docs/xxx` — 文档改进
- `refactor/xxx` — 重构（不改行为）
- `chore/xxx` — 杂项（依赖升级、CI 等）

### 3. 编码规范

**Rust**：
- 用 `cargo fmt` 格式化
- 用 `cargo clippy -- -D warnings` 检查（零警告）
- 公共函数加文档注释 `///`
- Windows 专用代码用 `#[cfg(windows)]` 包起来，提供 `#[cfg(not(windows))]` 占位

**JavaScript**：
- 2 空格缩进
- 不用分号（与现有代码一致）
- 函数式风格优先

**HTML/CSS**：
- CSS 类名用 kebab-case
- 不用 CSS 预处理器（保持原生）

### 4. 测试

目前没有自动化测试（Tauri 桌面应用测试较复杂）。请手动验证：

- [ ] `cargo check` 通过
- [ ] `npm run tauri dev` 能正常启动
- [ ] 拖文件到边缘 → 蓝色 → 绿色 → 消失
- [ ] Ctrl+Shift+V 弹菜单 → Enter 取出 → Ctrl+V 粘贴
- [ ] Space 多选 → Z 压缩 → Ctrl+V 粘贴 zip
- [ ] 按住菜单项拖到 Explorer 能复制文件
- [ ] Ctrl+Shift+, 打开设置，改一个值后重启能生效

### 5. 提交规范

用 [Conventional Commits](https://www.conventionalcommits.org/) 格式：

```
<type>(<scope>): <subject>

<body>

<footer>
```

**type**：`feat` / `fix` / `docs` / `style` / `refactor` / `perf` / `test` / `chore`
**scope**（可选）：`edge` / `menu` / `settings` / `store` / `clipboard` / `ole` / `hotkey` 等
**subject**：祈使句，不超过 50 字，结尾不加句号

**示例**：
```
feat(edge): 边缘条苏醒时加内发光阴影

把 box-shadow 从 0 加到 inset 0 0 16px，让蓝色发光更明显。
VLM 评分从 7/10 提到 8/10。

Closes #12
```

### 6. Push + Pull Request

```bash
git push origin feat/your-feature
```

到 Gitee 上发起 Pull Request，描述：
- 改了什么、为什么改
- 关联的 Issue 编号（`Closes #xx`）
- 截图（如果是 UI 改动）

## PR 审查标准

- [ ] CI 通过（如果配置了）
- [ ] `cargo check` + `cargo clippy` 零警告
- [ ] 手动测试清单全部通过
- [ ] 提交信息符合 Conventional Commits
- [ ] 不引入新的依赖（除非必要，需在 PR 说明里解释）
- [ ] 不修改 `Cargo.lock` 除非真的升级了依赖

## 行为准则

参与本项目即代表你同意遵守 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。请保持友善、尊重、建设性。

## 版本发布

- 用 [SemVer](https://semver.org/) 版本号：`MAJOR.MINOR.PATCH`
- 发布前在 [CHANGELOG.md](CHANGELOG.md) 写变更
- 打 Git tag：`git tag v0.1.0 && git push origin v0.1.0`
- 用 `npm run tauri build` 出 NSIS 安装包

## 联系

- Issue：[gitee.com/C-AiLab/cache-zone/issues](https://gitee.com/C-AiLab/cache-zone/issues)
- 邮件：`17357984+C-AiLab@user.noreply.gitee.com`

再次感谢你的贡献！
