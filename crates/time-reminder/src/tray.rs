//! 菜单栏图标与菜单。
//!
//! macOS 要求托盘图标在主线程、事件循环启动之后创建，
//! 所以由 App 在第一次 Tick 时调用 [`Tray::new`]。
//! 菜单事件通过全局 channel 投递，由 `PollTray` 订阅定时 `try_recv` 拉取。

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ToggleEnabled,
    OpenSettings,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    status: MenuItem,
    enabled: CheckMenuItem,
    open: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new() -> Result<Self, String> {
        let status = MenuItem::new("已暂停", false, None);
        let enabled = CheckMenuItem::new("开启提醒", true, false, None);
        let open = MenuItem::new("偏好设置…", true, None);
        let quit = MenuItem::new("退出", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &status,
            &PredefinedMenuItem::separator(),
            &enabled,
            &open,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_title("起来活动")
            .with_tooltip("起来活动一下")
            .build()
            .map_err(|e| e.to_string())?;

        Ok(Self { icon, status, enabled, open, quit })
    }

    /// 取出所有待处理的菜单点击。
    pub fn poll(&self) -> Vec<TrayAction> {
        // 图标本身的鼠标事件（悬停、点击）用不到，清空避免堆积。
        while TrayIconEvent::receiver().try_recv().is_ok() {}

        let mut out = Vec::new();
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            let id = &ev.id;
            let action = if id == self.enabled.id() {
                TrayAction::ToggleEnabled
            } else if id == self.open.id() {
                TrayAction::OpenSettings
            } else if id == self.quit.id() {
                TrayAction::Quit
            } else {
                continue;
            };
            out.push(action);
        }
        out
    }

    pub fn refresh(&self, title: &str, status: &str, enabled: bool) {
        self.icon.set_title(Some(title));
        self.status.set_text(status);
        self.enabled.set_checked(enabled);
    }
}
