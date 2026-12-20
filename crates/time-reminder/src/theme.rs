//! Anthropic 主题配色与组件样式（方向 A 日间暖纸 + 方向 C 夜间暖炭）。

use iced::widget::{button, container, progress_bar, text_input, toggler};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_primary: Color,
    pub bg_surface: Color,
    pub bg_elevated: Color,
    pub bg_card_shell: Color,
    pub bg_input: Color,
    pub bg_hover: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_soft: Color,
    pub accent_soft_text: Color,
    pub track_bg: Color,
    pub knob: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

/// 方向 A · Anthropic Light（暖羊皮纸 + 浅沙 + 陶土红）
pub const LIGHT: Palette = Palette {
    bg_primary: rgb(0xFA, 0xF9, 0xF5),       // #FAF9F5 暖纸
    bg_surface: rgb(0xF2, 0xF0, 0xE8),       // #F2F0E8 浅沙
    bg_elevated: rgb(0xFF, 0xFF, 0xFF),      // #FFFFFF 纸白
    bg_card_shell: rgb(0xFA, 0xF9, 0xF5),    // #FAF9F5 卡片底
    bg_input: rgb(0xFF, 0xFF, 0xFF),         // #FFFFFF 输入框
    bg_hover: rgb(0xEF, 0xEC, 0xE4),         // #EFECE4 悬停微暖
    border: rgb(0xE5, 0xE2, 0xD9),           // #E5E2D9 细边框
    border_strong: rgb(0xD5, 0xD1, 0xC5),    // #D5D1C5 强调边框
    text_primary: rgb(0x14, 0x14, 0x13),     // #141413 墨黑
    text_secondary: rgb(0x5E, 0x5C, 0x56),   // #5E5C56 暖灰
    text_muted: rgb(0x8A, 0x87, 0x7F),       // #8A877F 淡石灰
    accent: rgb(0xD9, 0x77, 0x57),           // #D97757 陶土红
    accent_hover: rgb(0xC4, 0x63, 0x43),     // #C46343 按压深陶土
    accent_soft: rgb(0xF7, 0xEA, 0xE4),      // #F7EAE4 柔和陶土底
    accent_soft_text: rgb(0x9A, 0x48, 0x2D), // #9A482D 柔和陶土字
    track_bg: rgb(0xE2, 0xDF, 0xD5),         // #E2DFD5 进度槽底
    knob: rgb(0xFF, 0xFF, 0xFF),             // #FFFFFF 开关滑块
};

/// 方向 C · Anthropic Dark（暖炭黑 + 抬升暖褐灰 + 陶土橙）
pub const DARK: Palette = Palette {
    bg_primary: rgb(0x19, 0x18, 0x17),       // #191817 暖炭黑
    bg_surface: rgb(0x23, 0x22, 0x20),       // #232220 抬升面
    bg_elevated: rgb(0x23, 0x22, 0x20),      // #232220 卡片底
    bg_card_shell: rgb(0x21, 0x20, 0x1D),    // #21201D 悬浮卡底
    bg_input: rgb(0x14, 0x14, 0x13),         // #141413 深墨输入框
    bg_hover: rgb(0x2E, 0x2C, 0x28),         // #2E2C28 悬停抬升
    border: rgb(0x33, 0x31, 0x2D),           // #33312D 暖炭细边框
    border_strong: rgb(0x43, 0x40, 0x3A),    // #43403A 强调边框
    text_primary: rgb(0xF4, 0xF2, 0xEC),     // #F4F2EC 暖象牙白
    text_secondary: rgb(0xA6, 0xA2, 0x98),   // #A6A298 暖石板灰
    text_muted: rgb(0x76, 0x72, 0x6A),       // #76726A 柔和暗灰
    accent: rgb(0xD9, 0x77, 0x57),           // #D97757 陶土橙
    accent_hover: rgb(0xE5, 0x86, 0x67),     // #E58667 亮陶土悬停
    accent_soft: rgb(0x38, 0x27, 0x21),      // 柔光陶土底
    accent_soft_text: rgb(0xE8, 0x96, 0x7B), // #E8967B 柔和陶土字
    track_bg: rgb(0x33, 0x31, 0x2D),         // #33312D 进度槽底
    knob: rgb(0xFA, 0xF9, 0xF5),             // #FAF9F5 开关滑块
};

pub fn palette(dark: bool) -> Palette {
    if dark { DARK } else { LIGHT }
}

pub fn app_theme(dark: bool) -> Theme {
    let p = palette(dark);
    Theme::custom(
        if dark { "Anthropic Dark" } else { "Anthropic Light" },
        iced::theme::Palette {
            background: p.bg_primary,
            text: p.text_primary,
            primary: p.accent,
            success: rgb(0x6D, 0xB0, 0x62),
            warning: rgb(0xDF, 0xB1, 0x50),
            danger: rgb(0xD9, 0x5B, 0x43),
        },
    )
}

pub fn page_bg(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.bg_primary)),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn status_card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.bg_surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn settings_group(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.bg_elevated)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn divider(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.border)),
        ..Default::default()
    }
}

pub fn accent_bar(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.accent)),
        ..Default::default()
    }
}

pub fn reminder_card_shell(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.bg_card_shell)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_strong,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn pill_badge(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_| container::Style {
        background: Some(Background::Color(p.accent_soft)),
        text_color: Some(p.accent_soft_text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn status_dot(active: bool, dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    let color = if active { p.accent } else { p.text_muted };
    move |_| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            button::Status::Disabled => p.track_bg,
            button::Status::Active => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
            ..Default::default()
        }
    }
}

pub fn secondary_button(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.bg_hover,
            _ => p.bg_elevated,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: p.border_strong,
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: Shadow::default(),
            ..Default::default()
        }
    }
}

pub fn stepper_button(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_, status| {
        let (bg, text_color) = match status {
            button::Status::Disabled => (p.bg_surface, p.text_muted),
            button::Status::Hovered | button::Status::Pressed => (p.bg_hover, p.text_primary),
            button::Status::Active => (p.bg_primary, p.text_primary),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 7.0.into(),
            },
            shadow: Shadow::default(),
            ..Default::default()
        }
    }
}

pub fn theme_toggle_button(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.bg_hover,
            _ => p.bg_surface,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_secondary,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 999.0.into(),
            },
            shadow: Shadow {
                color: Color::TRANSPARENT,
                offset: Vector::ZERO,
                blur_radius: 0.0,
            },
            ..Default::default()
        }
    }
}

pub fn numeric_input(dark: bool) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let p = palette(dark);
    move |_, status| {
        let border_color = match status {
            text_input::Status::Focused { .. } => p.accent,
            text_input::Status::Hovered => p.border_strong,
            _ => p.border,
        };
        text_input::Style {
            background: Background::Color(p.bg_input),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 7.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_soft,
        }
    }
}

pub fn anthropic_toggler(dark: bool) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    let p = palette(dark);
    move |theme, status| {
        let is_toggled = matches!(
            status,
            toggler::Status::Active { is_toggled: true }
                | toggler::Status::Hovered { is_toggled: true }
                | toggler::Status::Disabled { is_toggled: true }
        );
        let is_hovered = matches!(status, toggler::Status::Hovered { .. });
        let bg = if is_toggled {
            if is_hovered { p.accent_hover } else { p.accent }
        } else if is_hovered {
            p.border_strong
        } else {
            p.track_bg
        };
        toggler::Style {
            background: Background::Color(bg),
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: Background::Color(p.knob),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(p.text_primary),
            border_radius: Some(border::Radius::from(999.0)),
            padding_ratio: 0.12,
            ..toggler::default(theme, status)
        }
    }
}

pub fn anthropic_progress_bar(dark: bool) -> impl Fn(&Theme) -> progress_bar::Style {
    let p = palette(dark);
    move |_| progress_bar::Style {
        background: Background::Color(p.track_bg),
        bar: Background::Color(p.accent),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
    }
}
