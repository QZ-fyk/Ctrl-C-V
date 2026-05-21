# CHANGELOG — 开发变更日志

> 格式参考: [Keep a Changelog](https://keepachangelog.com/)

---

## [Unreleased]

### 2026-05-21

**Added — 项目初始化**
- 创建 `docs/` 和 `devlog/` 目录结构
- 编写 `docs/README.md`（开发总览与文档索引）
- 编写 `docs/requirements.md`（正式需求规格 v1.0）
- 编写 `devlog/TODO.md`（待办事项清单）
- 编写 `devlog/CHANGELOG.md`（本文件）
- 编写 `CLAUDE.md`（AI 助手项目指引）
- 确认 7 项关键技术决策

**Added — 技术选型与设计规范**
- 编写 `docs/tech-stack.md`（Tauri 2 + React 18 + Zustand + rusqlite + windows-rs）
- 编写 `docs/design-spec.md`（7 个组件规格、配色 Token、布局、交互、键盘操作）

**Added — 项目脚手架**
- 初始化 Tauri 2.x + React + TypeScript 项目（手动搭建）
- Rust 后端：`lib.rs`（4 个 Tauri commands 骨架）+ `main.rs` + `build.rs`
- Tauri 配置：窗口 420×580、系统托盘、全局快捷键 Ctrl+Shift+V、NSIS 打包
- React 前端：6 个组件骨架（SearchBar / ClipCard / CardList / SettingsBar / ConfirmDialog / Toast）
- Zustand 状态管理（items / search / settings / toast / confirmDialog）
- CSS Modules + 设计 Token（白色+淡蓝配色）
- 修复 MSVC 工具链：安装 `stable-x86_64-pc-windows-msvc`，生成 ICO 图标
- **验证通过**：`cargo check` + `tsc --noEmit` + `vite build` + `cargo build`（全量编译 2m09s）

**Added — Rust 后端核心**
- `win_ffi.rs` — 原始 Windows FFI 绑定（18 个 Win32 函数 + 结构体），彻底绕过 windows-rs 版本兼容问题
- `db.rs` — SQLite 数据库层：建表、CRUD、FTS5 全文搜索（含 LIKE 降级）、过期清理、去重
- `clipboard.rs` — 剪贴板监听器：创建隐藏消息窗口 + `AddClipboardFormatListener` + mpsc 通道通知
- `formats.rs` — 内容提取：纯文本（UTF-16）、HTML/RTF、DIB 位图转 PNG + 缩略图
- `cleanup.rs` — 定时过期清理（每 10 分钟 tokio interval）

**Added — 前后端连接**
- `App.tsx` — 监听 `clipboard-updated` 事件自动刷新列表，searchQuery 变化时重新获取
- `ClipCard.tsx` — 调用 Tauri invoke（restore_clipboard / toggle_pin / delete_item）
- `ConfirmDialog.tsx` — 确认后调用 delete_item 并更新本地状态
- 图片显示使用 `convertFileSrc` 加载本地文件

**Added — Phase 5: 全局热键与设置持久化**
- 全局热键 `Ctrl+Shift+V` 切换窗口显示/隐藏（Rust 端 `with_handler` 实现）
- 设置持久化模块 `settings.rs`：`AppSettings` 结构体 + `load()` / `save()` 读写 `config.json`
- 新增 Tauri commands：`get_settings`、`update_settings`
- 系统托盘：右键菜单（显示/隐藏窗口、退出）+ 左键单击切换窗口
- 前端 `App.tsx` 启动时加载设置，`SettingsBar.tsx` 变更时回存后端
- 存储有效期从硬编码改为读取用户设置
- **验证通过**：`cargo check` + `tsc --noEmit` + `vite build` + `cargo build`

**Added — Phase 7: 开机自启与打包配置**
- 开机自启模块 `startup.rs`：通过 `reg ADD/DELETE` 读写 `HKCU\...\Run` 注册表项
- 动态清理周期：`AppState` 存储 `Arc<AtomicI64>`，用户变更有效期后立即反映到清理 timer
- `update_settings` 命令同步处理持久化 + 启动项 + 清理周期三项变更
- NSIS 打包配置：`bundle.targets = "nsis"`，`installMode = currentUser`，语言选择器
- 清理 `is_suppressed` 死代码（无警告编译）
- 更新 CLAUDE.md（阶段进度、技术决策补充）
- **验证通过**：`cargo check` + `tsc --noEmit` + `vite build` + `cargo build`（零警告）

### 2026-05-21 (后续修订)

**Fixed — 运行时崩溃修复**
- 修复 `cleanup.rs` 中 `tokio::spawn` panic（Tauri 2 无 Tokio runtime）→ 改用 `std::thread::spawn` + `std::thread::sleep`
- 移除 `tokio` 依赖（不再需要）
- 修复 `tauri-plugin-global-shortcut` `with_handler` API 不存在 → 快捷键改为前端 JS `register()` 处理
- `cargo tauri dev` 实机验证通过

**Added — v0.2 卡片备注与永久保留**
- 卡片备注功能：点击备注按钮编辑，Enter 保存 / Esc 取消，内容持久化到 DB
- 永久保留功能：单独为卡片设置"永不清理"，带锁图标切换，不受过期影响
- 数据库迁移：`ALTER TABLE ADD COLUMN note` + `keep_forever`（自动检测，已有列则跳过）
- 新增 Tauri commands：`update_note`、`toggle_keep_forever`
- 清理逻辑更新：`WHERE ... AND COALESCE(keep_forever, 0) = 0` 排除永久保留项
- ClipCard UI 新增：备注编辑区（inline input）、锁按钮、永久保留卡片左侧蓝色边框
- **验证通过**：`cargo check` + `tsc --noEmit` + `vite build` + `cargo build`
