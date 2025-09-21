// 简单的 CGEventTap 测试程序
// 基于您提供的最小可运行示例

use core_graphics::event::{
    CGEvent, CGEventTap, CGEventTapLocation, CGEventTapOptions,
    CGEventTapPlacement, CGEventType, EventField, CGEventFlags,
};
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};

fn main() {
    println!("🚀 开始测试 CGEventTap");
    
    // 1. 创建 Tap：监听 KeyDown，插入队首，可拦截
    let tap = CGEventTap::new(
        CGEventTapLocation::Session,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![CGEventType::KeyDown],
        callback,
    );
    
    match tap {
        Ok(tap) => {
            println!("✅ CGEventTap 创建成功！");
            
            // 2. 把 Tap 的 Mach-port 源加到当前 RunLoop
            unsafe {
                let rl = CFRunLoop::get_current();
                match tap.mach_port.create_runloop_source(0) {
                    Ok(source) => {
                        println!("✅ RunLoop source 创建成功");
                        rl.add_source(&source, kCFRunLoopCommonModes);
                        tap.enable();
                        println!("🎯 热键监听已启动，按下 Ctrl+Shift+F 试试");
                        println!("按 Ctrl+C 退出程序");
                        CFRunLoop::run_current();          // 阻塞住，保持监听
                    }
                    Err(e) => {
                        println!("❌ 创建 RunLoop source 失败: {:?}", e);
                    }
                }
            }
        }
        Err(e) => {
            println!("❌ CGEventTap 创建失败: {:?}", e);
            println!("请检查：");
            println!("1. 是否已在【系统设置 > 隐私与安全性 > 辅助功能】中授权");
            println!("2. 二进制文件路径是否正确");
            println!("3. 是否需要重启终端或重新登录");
        }
    }
}

/// 3. 回调：返回 None 即拦截事件，Some(event) 则放行
fn callback(
    _proxy: core_graphics::sys::CGEventTapProxy,
    _ty: CGEventType,
    event: &CGEvent,
) -> Option<CGEvent> {
    // 3.1 拿到虚拟键码
    let keycode = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);

    // 3.2 拿到修饰键
    let flags = event.get_flags();
    let ctrl  = flags.contains(CGEventFlags::CGEventFlagControl);
    let shift = flags.contains(CGEventFlags::CGEventFlagShift);
    let cmd   = flags.contains(CGEventFlags::CGEventFlagCommand);

    println!("🔍 检测到按键: keycode={}, ctrl={}, shift={}, cmd={}", keycode, ctrl, shift, cmd);

    // 3.3 这里示例：Ctrl+Shift+F（键码 3）
    if ctrl && shift && keycode == 3 {
        println!("🎉 捕获到系统级热键 Ctrl+Shift+F，已拦截！");
        return None;   // 拦截，系统不再收到
    }
    
    // Alt+H 测试 (键码 4)
    if flags.contains(CGEventFlags::CGEventFlagAlternate) && keycode == 4 {
        println!("🎉 捕获到系统级热键 Alt+H，已拦截！");
        return None;
    }
    
    Some(event.clone()) // 其它键正常放行
}
