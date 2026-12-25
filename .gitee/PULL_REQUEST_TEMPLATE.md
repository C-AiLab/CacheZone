---

### Pull Request 模板

请复制下面的模板填写。

---

**关联 Issue**

Closes #

**改动简述**

一句话说明这个 PR 做了什么。

**改动类型**（删除不需要的）

- [ ] 新功能（feat）
- [ ] Bug 修复（fix）
- [ ] 文档（docs）
- [ ] 重构（refactor）
- [ ] 性能（perf）
- [ ] 杂项（chore）

**改动详情**

列出主要改动点，比如：
- 改了 xxx 模块的 yyy 逻辑
- 加了 zzz 配置项
- 重构了 aaa 函数

**手动测试清单**（请确认全部通过）

- [ ] `cargo check` 通过
- [ ] `cargo clippy -- -D warnings` 零警告
- [ ] `npm run tauri dev` 能正常启动
- [ ] 拖文件到边缘 → 蓝色 → 绿色 → 消失
- [ ] Ctrl+Shift+V 弹菜单 → Enter 取出 → Ctrl+V 粘贴
- [ ] Space 多选 → Z 压缩 → Ctrl+V 粘贴 zip
- [ ] 按住菜单项拖到 Explorer 能复制文件（如果是 OLE 相关改动）
- [ ] Ctrl+Shift+, 打开设置，改值后重启生效
- [ ] 没有引入新的依赖（或在此说明为什么必须加）

**截图**（如果是 UI 改动）

before / after 对比。

**Breaking changes**

是否有不兼容的变更？（如配置文件格式改了、热键默认值改了、IPC 命令签名改了）
如果没有，写"无"。

**额外说明**

任何其他想说的（设计决策、待优化点、后续计划等）。
