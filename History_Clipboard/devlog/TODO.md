# TODO — 待办事项

> 最后更新: 2026-05-21

---

## 阶段 0-2：项目初始化 + 技术选型 + UI 设计 ✅ 已完成

## 阶段 3：开发环境与脚手架 ✅ 已完成

## 阶段 4：Rust 后端核心 ✅ 已完成

- [x] SQLite 数据库 + FTS5 全文搜索
- [x] 剪贴板监听器（Win32 FFI + AddClipboardFormatListener）
- [x] 内容提取（纯文本/富文本/图片 DIB→PNG）
- [x] SHA-256 去重 + suppress 自排除
- [x] 4 个 Tauri commands（get_items / restore_clipboard / toggle_pin / delete_item）
- [x] 过期清理定时任务（每 10 分钟）

## 阶段 5：React 前端核心 ✅ 已完成

- [x] SearchBar（200ms 防抖搜索）
- [x] ClipCard（文本/图片/置顶/删除）
- [x] CardList（@tanstack/react-virtual 虚拟滚动）
- [x] SettingsBar（有效期选择 + 记录数）
- [x] ConfirmDialog（删除确认弹窗）
- [x] Toast（操作反馈通知）

## 阶段 6：系统集成 ✅ 已完成

- [x] 系统托盘（左键切换窗口 / 右键菜单）
- [x] 全局热键 Ctrl+Shift+V（切换窗口显示/隐藏）
- [x] 窗口位置/尺寸记忆（tauri-plugin-window-state）
- [x] 设置持久化（config.json）

## 阶段 7：打包与测试

- [x] 开机自启（`startup.rs` + 注册表 Run key）
- [x] 动态清理周期（`Arc<AtomicI64>` 共享状态）
- [x] NSIS 打包配置（`tauri.conf.json` bundle）
- [x] `cargo tauri dev` 实机验证 ✅
- [ ] 端到端功能测试
- [ ] `cargo tauri build` 构建 NSIS 安装包
- [ ] 编写用户 README
