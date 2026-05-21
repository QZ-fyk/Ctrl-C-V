# CLAUDE.md — AI 助手项目指引

## 项目简介

**Ctrl C & V** — Windows 桌面剪贴板管理工具。后台监听剪贴板变化，自动记录文本/图片，支持搜索和回溯粘贴。Tauri 2.x + React + TypeScript + Rust + SQLite。

## 关键文档索引

| 文件 | 说明 |
|------|------|
| [docs/README.md](docs/README.md) | 开发总览、项目结构、文档索引、开发阶段 |
| [docs/requirements.md](docs/requirements.md) | 正式需求规格，含功能、非功能需求及优先级 |
| [docs/tech-stack.md](docs/tech-stack.md) | 技术选型方案（Tauri 2 + React + Zustand + rusqlite + windows-rs 替代为 win_ffi） |
| [docs/design-spec.md](docs/design-spec.md) | UI/UX 设计规范（7 组件、配色 Token、布局、交互、键盘操作） |
| [docs/dev-plan.md](docs/dev-plan.md) | [待创建] 分阶段执行计划 |
| [devlog/TODO.md](devlog/TODO.md) | 当前待办事项清单 |
| [devlog/CHANGELOG.md](devlog/CHANGELOG.md) | 开发变更日志 |

## 当前工作阶段

**阶段 0：项目初始化与文档搭建** ✅ 已完成
**阶段 1：技术选型** ✅ 已完成
**阶段 2：UI/UX 设计规范** ✅ 已完成
**阶段 3：开发环境与脚手架** ✅ 已完成
**阶段 4：Rust 后端核心** ✅ 已完成（win_ffi / db / clipboard / formats / cleanup）
**阶段 5：React 前端核心** ✅ 已完成（6 组件 + Zustand store + CSS Modules）
**阶段 6：系统集成** ✅ 已完成（托盘菜单 + 全局热键 + 设置持久化）
**当前阶段：阶段 7 — 打包与实机测试**（实机验证 `cargo tauri dev`、NSIS 构建、用户文档）

## 开发原则

1. **小步快跑**：每次只做一个有限的功能单元，完成并验证后再推进下一步
2. **安全稳定**：修改前确保理解现有代码，避免引入回归
3. **文档先行**：需求或设计变更时，先更新对应文档再编码
4. **保持可运行**：每个阶段的结束状态应确保 `cargo tauri dev` 可正常启动
5. **需求变更流程**：用户提出变更 → 更新 `docs/requirements.md` → 记录 `devlog/CHANGELOG.md` → 调整 `devlog/TODO.md` → 执行

## 技术决策摘要

- **Tauri 2.x** 作为桌面框架（小体积、低内存、Rust 后端）
- **React + TypeScript** 作为前端 UI
- **SQLite (rusqlite)** 作为数据层，使用 FTS5 全文搜索
- **剪贴板恢复仅写入剪贴板**，不自动粘贴到焦点窗口
- **全局统一存储有效期**，置顶项不过期
- **富文本双存**：纯文本用于搜索/预览，原始格式用于还原
- **删除为永久删除**（确认弹窗），无回收站
- **Win32 API** 使用原始 FFI 绑定（`win_ffi.rs`），不依赖 `windows` crate
- **设置持久化** JSON 文件（`%APPDATA%\Ctrl C & V\config.json`），含有效期/最大记录数/开机自启
- **开机自启** 通过 `reg ADD` 写入注册表 Run key（`startup.rs`）
- **动态清理周期** 通过 `Arc<AtomicI64>` 共享状态，设置变更即时生效
- **打包** NSIS 安装包（`tauri.conf.json` bundle 配置），安装模式 `currentUser`
