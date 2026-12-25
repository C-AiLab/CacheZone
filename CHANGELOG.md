# 变更日志

本项目遵循 [SemVer 2.0.0](https://semver.org/lang/zh-CN/) 版本号规范。
变更类型：`新增` / `变更` / `修复` / `移除` / `安全` / `文档`。

## [Unreleased]

未发布，开发中。

## [0.1.0] - 2026-12-25

首个公开版本。

### 新增

- **边缘拖入**：屏幕上/左/右三条隐形窗口（6px），拖文件靠近时扩展到 20px 蓝色发光，松手时蓝转绿 120ms 后消失
- **取出菜单**：`Ctrl+Shift+V` 在鼠标右下角弹出列表，键盘上下选择 + 鼠标 hover 双轨
- **真 OLE 拖出**：按住菜单项拖到任意窗口（Explorer/微信/PS/浏览器上传框），通过 `IDataObject` + `IDropSource` + `DoDragDrop` 实现
- **多选 + Zip**：`Space` 多选后 `Enter` 自动打包 zip 取出；`Z` 强制 zip
- **快捷键**：
  - `Ctrl+Shift+V` 取出菜单
  - `Ctrl+Shift+C` 缓存当前剪贴板文本
  - `Ctrl+Shift+,` 打开设置窗口
  - `Ctrl+Shift+Q` 退出程序
- **设置窗口**：6 面板（通用 / 边缘 / 热键 / 菜单 / 存储 / 关于），含热键录制、滑块、开关、危险操作按钮
- **存储**：SQLite 索引 + `%APPDATA%/CacheZone/items/` 文件落盘
- **LRU 淘汰**：超容量自动淘汰最旧条目（默认 15%）
- **自动清理**：可配置 N 天未使用自动删除（默认关）
- **单实例锁**：lockfile 防止多开
- **完全隐形**：无主窗、无托盘、无任务栏图标，空闲内存 ~20MB
- **零网络**：无遥测、无自动更新检查、无云同步

### 安全

- 缓存文件**明文**存储，详见 [SECURITY.md](SECURITY.md)
- 取出操作写系统剪贴板 `CF_HDROP` 格式
- 不联网，无任何网络流量

### 已知限制

- 多显示器：当前仅在主屏创建边缘条
- 剪贴板图片缓存：`Ctrl+Shift+C` 仅支持文本，图片走拖入边缘

### 文档

- [README.md](README.md) — 项目介绍、构建说明
- [SECURITY.md](SECURITY.md) — 安全策略
- [CONTRIBUTING.md](CONTRIBUTING.md) — 贡献指南
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — 行为准则
- [LICENSE](LICENSE) — MIT

## 版本号说明

- **MAJOR**：不兼容的 API 变更（如配置文件格式改了）
- **MINOR**：向后兼容的新功能
- **PATCH**：Bug 修复

发布新版本时：
1. 更新 `Cargo.toml` 和 `package.json` 的 `version` 字段
2. 在本文件顶部加新版本段落
3. `git tag vX.Y.Z && git push origin vX.Y.Z`
4. `npm run tauri build` 出 NSIS 安装包
