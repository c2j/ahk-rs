下面给出一份可直接落地的「AutoHotkey → Rust」跨平台重写总体设计。  
目标：  
1. 先跑通 AHK 最小核心（热键、热字串、Send/Win 基本命令、简单控制流）  
2. 同一套源码在 Windows / Linux / macOS 上编译出原生可执行，并打包成 crates 供二次嵌入  
3. 阶段 0~3 可在 3 个月内完成，阶段 4~6 进入长期迭代  

------------------------------------------------  
一、仓库与工程结构  

ahk-rs/  
├─ Cargo.toml                 ← workspace 根  
├─ crates/  
│  ├─ ahk_core/               ← 平台无关的词法+解析+VM  
│  ├─ ahk_platform/           ← 平台抽象层（Hook、Send、Window）  
│  │   ├─ src/  
│  │   │   ├─ windows/  
│  │   │   ├─ unix/           ← Linux X11 + Wayland  
│  │   │   └─ macos/          ← macOS Quartz Event Tap  
│  ├─ ahk_builtin/            ← 200+ 内建命令实现  
│  ├─ ahk_rt/                 ← 可嵌入的 Rust API（no_std 可选）  
│  └─ ahk_cli/                ← 最终单文件二进制  
├─ scripts/                   ← 兼容旧版 *.ahk 用例  
├─ tests/                     ← 单元 + 集成测试  
├─ ffi/  
│  ├─ ahk_c_api/              ← 与旧 C/CPP 插件 ABI 兼容层  
│  └─ cbindgen.toml  
└─ docs/  

------------------------------------------------  
二、阶段划分与里程碑  

阶段 0　Pre-study（1 w）  
- 用 cargo-msrv 锁定 1.78 为最小 Rust 版本  
- 拟定官方 *.ahk 语法子集（热键、热字串、Send、Run、If/Else、Loop、MsgBox）  
- 输出「语法兼容清单」  

阶段 1　Lexer & Parser（2 w）  
- 手写递归下降或 nom 解析器；AST 节点与 AHK v1 文档一一对应  
- 错误恢复采用“同步令牌”策略，一次报多错  
- 完成单元测试覆盖率 ≥ 90 %  

阶段 2　VM & 运行时（3 w）  
- Stack-based 寄存器混合 VM（指令 ≤ 80 条）  
- 值类型：String / Int / Float / Object（先只支持 Map）  
- 内置函数注册表：ahk_builtin::register()  
- 支持 #Include 与动态脚本 eval()  

阶段 3　平台抽象层 PAL（4 w）  
目标：统一 trait，三套实现，Windows 先达到 feature parity  

trait HotkeyHook {  
    fn register(&mut self, mod: Mod, vk: u32, cb: Box<dyn Fn()>) -> Result<Id>;  
    fn unregister(&mut self, id: Id) -> Result<()>;  
}  
trait Keyboard {  
    fn send(keys: &str) -> Result<()>;  
}  
trait Window {  
    fn find(title: &str) -> Result<Handle>;  
    fn activate(h: Handle) -> Result<()>;  
}  

- Windows：  
  – 键盘钩子：SetWindowsHookEx WH_KEYBOARD_LL → windows-rs  
  – 鼠标钩子：WH_MOUSE_LL  
  – SendInput / keybd_event  
- Linux：  
  – X11：xcb + xtest；Wayland：zwp_virtual_keyboard_v1 + libei（回退）  
  – 窗口匹配：EWMH + _NET_WM_NAME  
- macOS：  
  – Quartz Event Tap (kCGEventMaskKeyDown/UP)  
  – 发送：CGEventCreateKeyboardEvent + Quartz Event Post  
  – 窗口：AX API + CGWindowListCopyWindowInfo  

阶段 4　内建命令迁移（长期）  
- 每双周一个迭代，一次迁移 8~10 条命令  
- 优先级：窗口类 > 字符操作 > 文件 IO > Reg / Ini  
- 用 Rust 的 const fn + phf 做命令名哈希，O(1) 分派  

阶段 5　跨平台打包 & CI（并行）  
- GitHub Actions matrix：  
  – windows-latest → x86_64-pc-windows-msvc  
  – ubuntu-latest → x86_64-unknown-linux-gnu / musl  
  – macos-latest → x86_64-apple-darwin + aarch64-apple-darwin  
- 产出：  
  – ahk-rs-x86_64.msi / .deb / .pkg  
  – 单文件 zip（内含可执行 + 最小 runtime）  
- 交叉编译：用 cross 或 cargo-zigbuild，Release 体积 < 5 MB（strip + lto + upx）  

阶段 6　插件 & 向后兼容  
- 提供 ahk_c_api.dll / .so / .dylib，导出 ahk_exec、ahk_assign、ahk_call  
- 用 cxx / bindgen 把旧 C/CPP 插件无缝挂到新 VM  
- 未来可做双向 FFI：Rust 脚本 → 调用 C 插件；C 程序 → 嵌入 Rust 引擎  

------------------------------------------------  
三、关键技术决策  

1. 异步模型  
- VM 内部单线程 + 事件队列（channel）  
- 平台钩子回调仅做“最小拷贝”后立即推队列，防止死锁  
- 对外 API 可选 tokio feature，但默认保持无 async 依赖，方便 no_std 嵌入  

2. 内存与安全  
- 完全 #![forbid(unsafe_code)] 除 ahk_platform 内部  
- 所有平台相关 unsafe 模块集中在 crates/ahk_platform/src/ffi  
- 用 cargo-deny 审计漏洞与许可证冲突  

3. 脚本与宿主通信  
- 提供两种嵌入模式  
  a) 静态链接：rust 二进制直接 include_str!(“default.ahk”)  
  b) 动态：运行时 load()，支持热重载（文件系统 watch）  

4. 日志与调试  
- 统一使用 tracing crate，支持 fmt + json + ETW（Windows）  
- 开启 feature=debug 后，VM 每条指令可打印 Stack 快照  
- 对外提供 DAP（Debug Adapter Protocol）桩，后期可接 VS Code 插件  

------------------------------------------------  
四、接口与使用示例  

// Rust 侧嵌入  
use ahk_rt::{Engine, Error};  

fn main() -> Result<(), Error> {  
    let mut engine = Engine::new();  
    engine.load_file("demo.ahk")?;  
    engine.run()  
}  

// demo.ahk（与旧语法 100 % 兼容）  
^j::  
Send, Hello from Rust-AHK  
return  

------------------------------------------------  
五、验证矩阵  

| 平台     | 热键 | 热字串 | Send | WinActivate | Loop | IfMsgBox |  
|----------|------|--------|------|-------------|------|----------|  
| Windows  | ✔    | ✔      | ✔    | ✔           | ✔    | ✔        |  
| Linux    | ✔    | ✔      | ✔    | ◐（X11）    | ✔    | ✔        |  
| macOS    | ✔    | ✔      | ✔    | ◐（AX API） | ✔    | ✔        |  

◐ = 部分限制（Wayland 需 Compositor 支持虚拟键盘；macOS 需辅助功能授权）  

------------------------------------------------  
六、时间线与人力估算  

阶段 0~3 可 1 人全职 + 1 人 CR，共 10 周交付 MVP（含 CI + 单元测试）  
阶段 4 起每双周发版，预计 6~8 个月达到 AHK v1 80 % 语法兼容  
届时即可开始邀请社区脚本作者试用，并收集性能/兼容性反馈  

------------------------------------------------  
七、风险与对策  

1. Wayland 安全模型禁止全局键监听  
   → 提供 Portal + libei 回退；文档提示用户启用 GNOME “InputCapture” 实验接口  

2. macOS 隐私限制  
   → 在 .pkg 安装器内自动弹“辅助功能授权”向导；首次启动提示用户  

3. 旧脚本用到 Windows -only 命令（RegRead, DllCall 等）  
   → 运行时检测，若在非 Win 平台调用则返回空并写入 tracing::warn!  

4. 体积膨胀  
   → 默认 lto = true, codegen-units = 1, strip = true；把内建命令做成 feature flag，可 cargo build --no-default-features 裁剪到 2 MB 左右  

------------------------------------------------  
八、下一步可执行清单（Today）  

- [ ] 开空仓库 ahk-rs，推初始 README & LICENSE (MIT/Apache-2.0 双证)  
- [ ] 用 cargo new --lib ahk_core 建立 workspace  
- [ ] 写阶段 0 文档：语法兼容清单 + 解析器 EBNF  
- [ ] 设置 GitHub Actions matrix（Windows+Linux+macOS）  
- [ ] 起草 trait 清单（见阶段 3）并 push RFC PR，邀请 Review  

照此执行，即可在 10 周内拿到可运行的跨平台 AHK MVP，并具备长期演进的清晰路线图。祝编码顺利!