//! 平台适配层：用 trait 把 UI 和操作系统隔开。
//!
//! - [`MacPlatform`]：真实的 macOS 实现；
//! - [`MockPlatform`]：空闲时长可手动设定，供单测和 `--demo` 使用。

use std::sync::atomic::{AtomicU64, Ordering};

pub trait Platform {
    /// 距离最后一次键盘 / 鼠标输入过去了多少秒。
    fn idle_seconds(&self) -> f64;
    /// 隐藏 Dock 图标，只留菜单栏图标。需要在主线程、事件循环启动后调用。
    fn hide_dock_icon(&self);
}

/// 返回当前平台的默认实现。
pub fn native() -> Box<dyn Platform> {
    #[cfg(target_os = "macos")]
    {
        Box::new(MacPlatform)
    }
    #[cfg(not(target_os = "macos"))]
    {
        tracing::warn!("非 macOS 平台，使用 MockPlatform");
        Box::new(MockPlatform::default())
    }
}

#[cfg(target_os = "macos")]
pub use mac::MacPlatform;

#[cfg(target_os = "macos")]
mod mac {
    use super::Platform;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

    /// kCGEventSourceStateCombinedSessionState
    const COMBINED_SESSION_STATE: i32 = 0;
    /// kCGAnyInputEventType
    const ANY_INPUT_EVENT_TYPE: u32 = !0;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
    }

    pub struct MacPlatform;

    impl Platform for MacPlatform {
        fn idle_seconds(&self) -> f64 {
            // 读取系统级输入事件时间戳，不需要辅助功能权限。
            unsafe {
                CGEventSourceSecondsSinceLastEventType(
                    COMBINED_SESSION_STATE,
                    ANY_INPUT_EVENT_TYPE,
                )
            }
        }

        fn hide_dock_icon(&self) {
            let Some(mtm) = MainThreadMarker::new() else {
                tracing::warn!("hide_dock_icon 不在主线程上调用，已忽略");
                return;
            };
            let app = NSApplication::sharedApplication(mtm);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        }
    }
}

/// 测试用平台：空闲时长可以手动设置。
#[derive(Debug, Default)]
pub struct MockPlatform {
    idle_bits: AtomicU64,
}

impl MockPlatform {
    pub fn set_idle_seconds(&self, secs: f64) {
        self.idle_bits.store(secs.to_bits(), Ordering::Relaxed);
    }
}

impl Platform for MockPlatform {
    fn idle_seconds(&self) -> f64 {
        f64::from_bits(self.idle_bits.load(Ordering::Relaxed))
    }

    fn hide_dock_icon(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_idle_roundtrip() {
        let p = MockPlatform::default();
        assert_eq!(p.idle_seconds(), 0.0);
        p.set_idle_seconds(301.5);
        assert_eq!(p.idle_seconds(), 301.5);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_idle_is_non_negative() {
        assert!(MacPlatform.idle_seconds() >= 0.0);
    }
}
