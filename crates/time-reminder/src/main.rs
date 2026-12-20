//! time-reminder：定时提醒你起来活动一下。
//!
//! iced daemon 管理两类窗口：偏好设置窗口、悬浮提醒卡片。
//! 菜单栏图标由 `tray-icon` 提供。领域逻辑全部在 `reminder-domain`。
//!
//! 参数：`--demo` 使用 MockPlatform（空闲时长恒为 0，不读系统输入）。

mod config;
mod theme;
mod tray;

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::font::Weight;
use iced::widget::{Space, button, column, container, progress_bar, row, text, text_input, toggler};
use iced::{Alignment, Element, Font, Length, Size, Subscription, Task, Theme, alignment, window};
use reminder_domain::{Command, Effect, MINUTE_MS, Phase, Reminder, Settings, format_countdown};
use reminder_platform::{MockPlatform, Platform};
use tracing_subscriber::EnvFilter;

use crate::tray::{Tray, TrayAction};

const FONT_REGULAR: Font = Font::with_name("PingFang SC");
const FONT_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..FONT_REGULAR
};

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    iced::daemon(App::boot, App::update, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(FONT_REGULAR)
        .run()
}

/// 三个可在设置窗口里调整的分钟数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Interval,
    Snooze,
    Idle,
}

impl Field {
    fn get(self, s: &Settings) -> u32 {
        match self {
            Field::Interval => s.interval_min,
            Field::Snooze => s.snooze_min,
            Field::Idle => s.idle_threshold_min,
        }
    }

    fn set(self, s: &mut Settings, v: u32) {
        match self {
            Field::Interval => s.interval_min = v,
            Field::Snooze => s.snooze_min = v,
            Field::Idle => s.idle_threshold_min = v,
        }
    }

    fn range(self) -> std::ops::RangeInclusive<u32> {
        match self {
            Field::Interval => Settings::INTERVAL_RANGE,
            Field::Snooze => Settings::SNOOZE_RANGE,
            Field::Idle => Settings::IDLE_RANGE,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    PollTray,
    ToggleEnabled(bool),
    ToggleDarkMode,
    Adjust(Field, i32),
    EditField(Field, String),
    SubmitField(Field),
    GotUp,
    Snooze,
    OpenSettings,
    WindowClosed(window::Id),
    Quit,
}

struct App {
    reminder: Reminder,
    platform: Box<dyn Platform>,
    config_path: PathBuf,
    dark_mode: bool,
    tray: Option<Tray>,
    settings_window: Option<window::Id>,
    card_window: Option<window::Id>,
    now_ms: u64,
    /// 正在输入中的分钟数（尚未回车提交）。
    editing: Option<(Field, String)>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let demo = std::env::args().any(|a| a == "--demo");
        let platform: Box<dyn Platform> = if demo {
            tracing::info!("--demo：使用 MockPlatform");
            Box::new(MockPlatform::default())
        } else {
            reminder_platform::native()
        };

        let config_path = config::config_path();
        let cfg = config::load(&config_path);
        tracing::info!("配置文件 {}：{cfg:?}", config_path.display());

        let mut app = Self {
            reminder: Reminder::new(cfg.into()),
            platform,
            config_path,
            dark_mode: cfg.dark_mode,
            tray: None,
            settings_window: None,
            card_window: None,
            now_ms: now_ms(),
            editing: None,
        };
        let task = app.open_settings();
        (app, task)
    }

    fn title(&self, _id: window::Id) -> String {
        "起来活动一下".into()
    }

    fn theme(&self, _id: window::Id) -> Theme {
        theme::app_theme(self.dark_mode)
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            iced::time::every(Duration::from_millis(250)).map(|_| Message::PollTray),
            window::close_events().map(Message::WindowClosed),
        ])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        self.now_ms = now_ms();
        match message {
            Message::Tick => {
                if self.tray.is_none() {
                    self.init_tray();
                }
                let idle = self.platform.idle_seconds();
                let fx = self.reminder.tick(self.now_ms, idle);
                self.refresh_tray();
                self.apply(fx)
            }
            Message::PollTray => {
                let actions = self.tray.as_ref().map(Tray::poll).unwrap_or_default();
                let tasks: Vec<_> = actions
                    .into_iter()
                    .map(|action| {
                        let msg = match action {
                            TrayAction::ToggleEnabled => {
                                Message::ToggleEnabled(!self.reminder.is_enabled())
                            }
                            TrayAction::OpenSettings => Message::OpenSettings,
                            TrayAction::Quit => Message::Quit,
                        };
                        self.update(msg)
                    })
                    .collect();
                Task::batch(tasks)
            }
            Message::ToggleEnabled(on) => {
                self.command(if on { Command::Enable } else { Command::Disable })
            }
            Message::ToggleDarkMode => {
                self.dark_mode = !self.dark_mode;
                self.save_config();
                Task::none()
            }
            Message::Adjust(field, d) => {
                self.editing = None;
                let mut s = self.reminder.settings();
                let v = field.get(&s).saturating_add_signed(d);
                field.set(&mut s, v);
                self.update_settings(s)
            }
            Message::EditField(field, input) => {
                let digits: String = input
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .take(3)
                    .collect();
                self.editing = Some((field, digits));
                Task::none()
            }
            Message::SubmitField(field) => {
                let draft = match self.editing.take() {
                    Some((f, text)) if f == field => text,
                    other => {
                        self.editing = other;
                        return Task::none();
                    }
                };
                match draft.parse::<u32>() {
                    Ok(v) => {
                        let mut s = self.reminder.settings();
                        field.set(&mut s, v);
                        self.update_settings(s)
                    }
                    // 空输入或非法值：撤销编辑，恢复显示原值。
                    Err(_) => Task::none(),
                }
            }
            Message::GotUp => self.command(Command::GotUp),
            Message::Snooze => self.command(Command::Snooze),
            Message::OpenSettings => self.open_settings(),
            Message::WindowClosed(id) => {
                if self.settings_window == Some(id) {
                    self.settings_window = None;
                    self.editing = None;
                    Task::none()
                } else if self.card_window == Some(id) {
                    // 卡片被系统方式关掉（如 ⌘W），按「我起来了」处理。
                    self.card_window = None;
                    self.command(Command::GotUp)
                } else {
                    Task::none()
                }
            }
            Message::Quit => iced::exit(),
        }
    }

    /// 该字段当前是否处于输入中，是的话返回输入框里的草稿。
    fn draft(&self, field: Field) -> Option<&str> {
        match &self.editing {
            Some((f, text)) if *f == field => Some(text.as_str()),
            _ => None,
        }
    }

    fn command(&mut self, cmd: Command) -> Task<Message> {
        let fx = self.reminder.handle(cmd, self.now_ms);
        self.refresh_tray();
        self.apply(fx)
    }

    fn update_settings(&mut self, settings: Settings) -> Task<Message> {
        let task = self.command(Command::UpdateSettings(settings));
        self.save_config();
        task
    }

    fn save_config(&self) {
        let cfg = config::Config::from_settings(self.reminder.settings(), self.dark_mode);
        if let Err(e) = config::save(&self.config_path, &cfg) {
            tracing::error!("保存配置失败：{e}");
        }
    }

    fn apply(&mut self, effects: Vec<Effect>) -> Task<Message> {
        let mut tasks = Vec::new();
        for effect in effects {
            match effect {
                Effect::ShowCard { test: false } => tasks.push(self.show_card()),
                Effect::HideCard { test: false } => tasks.push(self.hide_card()),
                Effect::ShowCard { test: true } | Effect::HideCard { test: true } => {}
            }
        }
        Task::batch(tasks)
    }

    fn init_tray(&mut self) {
        // 事件循环已经在跑了，这时隐藏 Dock 图标才不会被 winit 覆盖。
        self.platform.hide_dock_icon();
        match Tray::new() {
            Ok(tray) => {
                self.tray = Some(tray);
                self.refresh_tray();
            }
            Err(e) => tracing::error!("创建菜单栏图标失败：{e}"),
        }
    }

    fn refresh_tray(&self) {
        let Some(tray) = &self.tray else { return };
        let (title, status) = self.status_text();
        tray.refresh(&title, &status, self.reminder.is_enabled());
    }

    /// (菜单栏标题, 状态描述)
    fn status_text(&self) -> (String, String) {
        let remaining = self.reminder.remaining_ms(self.now_ms).map(format_countdown);
        match (self.reminder.phase(), remaining) {
            (Phase::Counting { .. }, Some(r)) => (format!("{r}"), format!("{r} 后提醒起身")),
            (Phase::Snoozed { .. }, Some(r)) => (format!("稍后 {r}"), format!("贪睡中，{r} 后再提醒")),
            (Phase::CardShown, _) => ("活动一下".into(), "该起来活动一下了".into()),
            _ => ("已暂停".into(), "提醒已暂停".into()),
        }
    }

    /// 当前周期已过进度（0.0..=1.0）。
    fn progress_ratio(&self) -> f32 {
        let s = self.reminder.settings();
        match self.reminder.phase() {
            Phase::Counting { .. } => {
                let total = (u64::from(s.interval_min) * MINUTE_MS).max(1);
                let rem = self.reminder.remaining_ms(self.now_ms).unwrap_or(total);
                (1.0 - (rem as f32 / total as f32)).clamp(0.0, 1.0)
            }
            Phase::Snoozed { .. } => {
                let total = (u64::from(s.snooze_min) * MINUTE_MS).max(1);
                let rem = self.reminder.remaining_ms(self.now_ms).unwrap_or(total);
                (1.0 - (rem as f32 / total as f32)).clamp(0.0, 1.0)
            }
            Phase::CardShown => 1.0,
            Phase::Off => 0.0,
        }
    }

    fn open_settings(&mut self) -> Task<Message> {
        if let Some(id) = self.settings_window {
            return window::gain_focus(id);
        }
        let (id, open) = window::open(window::Settings {
            size: Size::new(436.0, 506.0),
            resizable: false,
            ..window::Settings::default()
        });
        self.settings_window = Some(id);
        open.discard()
    }

    fn show_card(&mut self) -> Task<Message> {
        if let Some(id) = self.card_window {
            return window::gain_focus(id);
        }
        let (id, open) = window::open(window::Settings {
            size: Size::new(420.0, 214.0),
            position: window::Position::Centered,
            resizable: false,
            decorations: false,
            level: window::Level::AlwaysOnTop,
            exit_on_close_request: true,
            ..window::Settings::default()
        });
        self.card_window = Some(id);
        Task::batch([open.discard(), window::gain_focus(id)])
    }

    fn hide_card(&mut self) -> Task<Message> {
        match self.card_window.take() {
            Some(id) => window::close(id),
            None => Task::none(),
        }
    }

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        if Some(id) == self.card_window {
            self.card_view()
        } else {
            self.settings_view()
        }
    }

    fn card_view(&self) -> Element<'_, Message> {
        let dark = self.dark_mode;
        let p = theme::palette(dark);
        let s = self.reminder.settings();

        let top_bar = container(Space::new().width(Length::Fill).height(Length::Fixed(4.0)))
            .width(Length::Fill)
            .style(theme::accent_bar(dark));

        let badge = container(
            text(format!("已坐 {} 分钟", s.interval_min))
                .size(12)
                .font(FONT_SEMIBOLD)
                .color(p.accent_soft_text),
        )
        .padding([4, 10])
        .style(theme::pill_badge(dark));

        let header = row![
            text("起来活动一下")
                .size(22)
                .font(FONT_SEMIBOLD)
                .color(p.text_primary),
            Space::new().width(Length::Fill),
            badge,
        ]
        .align_y(Alignment::Center);

        let desc = text(
            "站起来走动两分钟、喝口温水、看看远处，让肩颈和眼睛稍微放松一下。",
        )
        .size(14)
        .color(p.text_secondary)
        .line_height(1.55);

        let snooze_btn = button(
            text(format!("{} 分钟后再提醒", s.snooze_min))
                .size(14)
                .font(FONT_SEMIBOLD),
        )
        .padding([9, 16])
        .style(theme::secondary_button(dark))
        .on_press(Message::Snooze);

        let got_up_btn = button(text("我起来了").size(14).font(FONT_SEMIBOLD))
            .padding([9, 20])
            .style(theme::primary_button(dark))
            .on_press(Message::GotUp);

        let actions = row![Space::new().width(Length::Fill), snooze_btn, got_up_btn]
            .spacing(10)
            .align_y(Alignment::Center);

        let inner = column![header, desc, Space::new().height(Length::Fill), actions]
            .spacing(14)
            .padding([24, 28]);

        let body = column![top_bar, inner].height(Length::Fill);

        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::reminder_card_shell(dark))
            .into()
    }

    fn settings_view(&self) -> Element<'_, Message> {
        let dark = self.dark_mode;
        let p = theme::palette(dark);
        let s = self.reminder.settings();
        let enabled = self.reminder.is_enabled();

        // 1. 顶部品牌行 + 夜间模式切换 + 总开关
        let theme_label = if dark { "日间" } else { "夜间" };
        let theme_btn = button(text(theme_label).size(12).font(FONT_SEMIBOLD))
            .padding([5, 12])
            .style(theme::theme_toggle_button(dark))
            .on_press(Message::ToggleDarkMode);

        let master_toggle = toggler(enabled)
            .size(26)
            .style(theme::anthropic_toggler(dark))
            .on_toggle(Message::ToggleEnabled);

        let header = row![
            column![
                text("久坐提醒")
                    .size(20)
                    .font(FONT_SEMIBOLD)
                    .color(p.text_primary),
                text("定时起身活动，保持专注与舒适")
                    .size(13)
                    .color(p.text_secondary),
            ]
            .spacing(3),
            Space::new().width(Length::Fill),
            theme_btn,
            master_toggle,
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        // 2. 实时专注状态卡
        let remaining = self.reminder.remaining_ms(self.now_ms).map(format_countdown);
        let (phase_label, cycle_label, countdown_str, countdown_hint) =
            match (self.reminder.phase(), remaining) {
                (Phase::Counting { .. }, Some(r)) => (
                    "正在计时",
                    format!("{} 分钟周期", s.interval_min),
                    r,
                    "后提醒起身",
                ),
                (Phase::Snoozed { .. }, Some(r)) => (
                    "贪睡中",
                    format!("延后 {} 分钟", s.snooze_min),
                    r,
                    "后再提醒",
                ),
                (Phase::CardShown, _) => (
                    "该活动了",
                    format!("已坐 {} 分钟", s.interval_min),
                    "00:00".into(),
                    "请起身走走",
                ),
                _ => (
                    "已暂停",
                    format!("{} 分钟周期", s.interval_min),
                    format!("{:02}:00", s.interval_min),
                    "开启后开始计时",
                ),
            };

        let dot = container(Space::new().width(Length::Fixed(8.0)).height(Length::Fixed(8.0)))
            .style(theme::status_dot(enabled, dark));

        let status_top = row![
            dot,
            text(phase_label)
                .size(13)
                .font(FONT_SEMIBOLD)
                .color(p.text_secondary),
            Space::new().width(Length::Fill),
            text(cycle_label).size(13).color(p.text_secondary),
        ]
        .spacing(7)
        .align_y(Alignment::Center);

        let countdown_row = row![
            text(countdown_str)
                .size(36)
                .font(FONT_SEMIBOLD)
                .color(if enabled { p.text_primary } else { p.text_muted }),
            Space::new().width(Length::Fill),
            text(countdown_hint).size(13).color(p.text_secondary),
        ]
        .align_y(Alignment::End);

        let bar = progress_bar(0.0..=1.0, self.progress_ratio())
            .length(Length::Fill)
            .girth(Length::Fixed(5.0))
            .style(theme::anthropic_progress_bar(dark));

        let status_card = container(
            column![status_top, countdown_row, bar]
                .spacing(12)
                .width(Length::Fill),
        )
        .padding([18, 20])
        .width(Length::Fill)
        .style(theme::status_card(dark));

        // 3. 分组参数设置卡
        let sep = || {
            container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
                .width(Length::Fill)
                .style(theme::divider(dark))
        };

        let settings_card = container(
            column![
                setting_row(
                    "提醒间隔",
                    "连续使用电脑多久提醒",
                    Field::Interval,
                    s.interval_min,
                    self.draft(Field::Interval),
                    dark,
                ),
                sep(),
                setting_row(
                    "贪睡时长",
                    "选择稍后提醒时的延后时长",
                    Field::Snooze,
                    s.snooze_min,
                    self.draft(Field::Snooze),
                    dark,
                ),
                sep(),
                setting_row(
                    "离开自动重置",
                    "无操作满此时长视为已休息",
                    Field::Idle,
                    s.idle_threshold_min,
                    self.draft(Field::Idle),
                    dark,
                ),
            ]
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .style(theme::settings_group(dark));

        // 4. 极简底部说明
        let footer = row![
            text("合盖休眠或离开后将自动重新计时")
                .size(12)
                .color(p.text_muted),
            Space::new().width(Length::Fill),
            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                .size(12)
                .color(p.text_muted),
        ]
        .align_y(Alignment::Center);

        let content = column![
            header,
            status_card,
            settings_card,
            Space::new().height(Length::Fill),
            footer,
        ]
        .spacing(18)
        .padding(24)
        .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::page_bg(dark))
            .into()
    }
}

fn setting_row<'a>(
    title: &'a str,
    desc: &'a str,
    field: Field,
    value: u32,
    draft: Option<&str>,
    dark: bool,
) -> Element<'a, Message> {
    let p = theme::palette(dark);
    let range = field.range();
    let shown = draft.map_or_else(|| value.to_string(), str::to_owned);

    let dec_btn = button(
        text("−")
            .size(15)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .padding(0)
    .style(theme::stepper_button(dark))
    .on_press_maybe((value > *range.start()).then(|| Message::Adjust(field, -1)));

    let input = text_input("", &shown)
        .on_input(move |s| Message::EditField(field, s))
        .on_submit(Message::SubmitField(field))
        .width(Length::Fixed(48.0))
        .padding([4, 6])
        .size(14)
        .align_x(alignment::Horizontal::Center)
        .style(theme::numeric_input(dark));

    let inc_btn = button(
        text("+")
            .size(15)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center),
    )
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(28.0))
    .padding(0)
    .style(theme::stepper_button(dark))
    .on_press_maybe((value < *range.end()).then(|| Message::Adjust(field, 1)));

    let controls = row![
        dec_btn,
        input,
        inc_btn,
        text("分钟").size(12).color(p.text_secondary),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    row![
        column![
            text(title)
                .size(14)
                .font(FONT_SEMIBOLD)
                .color(p.text_primary),
            text(desc).size(12).color(p.text_muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        controls,
    ]
    .spacing(12)
    .padding([14, 16])
    .align_y(Alignment::Center)
    .into()
}
