//! 提醒领域逻辑：纯状态机，不做任何 IO。
//!
//! 时间（`now_ms`，Unix 毫秒）和空闲时长（`idle_secs`）都由外部注入，
//! 因此可以在纯内存里做单元测试。UI 层负责：
//! - 每秒调用一次 [`Reminder::tick`]；
//! - 用户操作时调用 [`Reminder::handle`]；
//! - 执行返回的 [`Effect`]（显示 / 隐藏卡片）。

use std::ops::RangeInclusive;

pub const SECOND_MS: u64 = 1_000;
pub const MINUTE_MS: u64 = 60 * SECOND_MS;
/// 「测试（5 秒）」的延迟。
pub const TEST_DELAY_MS: u64 = 5 * SECOND_MS;
/// 两次 tick 间隔超过这个值，就认为机器睡眠过（合盖 / 休眠）。
pub const SLEEP_GAP_MS: u64 = 60 * SECOND_MS;

/// 用户可调的设置（会被持久化）。单位都是分钟。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub interval_min: u32,
    pub snooze_min: u32,
    pub idle_threshold_min: u32,
}

impl Settings {
    pub const INTERVAL_RANGE: RangeInclusive<u32> = 1..=60;
    pub const SNOOZE_RANGE: RangeInclusive<u32> = 1..=30;
    pub const IDLE_RANGE: RangeInclusive<u32> = 1..=30;

    /// 把每个字段夹到合法范围内。
    pub fn clamped(self) -> Self {
        fn clamp(v: u32, r: &RangeInclusive<u32>) -> u32 {
            v.clamp(*r.start(), *r.end())
        }
        Self {
            interval_min: clamp(self.interval_min, &Self::INTERVAL_RANGE),
            snooze_min: clamp(self.snooze_min, &Self::SNOOZE_RANGE),
            idle_threshold_min: clamp(self.idle_threshold_min, &Self::IDLE_RANGE),
        }
    }

    fn interval_ms(&self) -> u64 {
        u64::from(self.interval_min) * MINUTE_MS
    }

    fn snooze_ms(&self) -> u64 {
        u64::from(self.snooze_min) * MINUTE_MS
    }

    fn idle_threshold_secs(&self) -> f64 {
        f64::from(self.idle_threshold_min) * 60.0
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval_min: 30,
            snooze_min: 5,
            idle_threshold_min: 5,
        }
    }
}

/// 正式提醒的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 总开关关闭：不计时、不检测空闲。
    Off,
    /// 计时中，到 `due_ms` 弹卡片。
    Counting { due_ms: u64 },
    /// 卡片显示中，等用户点按钮。
    CardShown,
    /// 贪睡中，到 `due_ms` 再弹卡片。
    Snoozed { due_ms: u64 },
}

/// 用户操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Enable,
    Disable,
    /// 「我起来了」
    GotUp,
    /// 「N 分钟后再提醒」
    Snooze,
    /// 「测试（5 秒）」
    StartTest,
    /// 测试卡片上任意按钮
    DismissTest,
    UpdateSettings(Settings),
}

/// 交给 UI 层执行的副作用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    ShowCard { test: bool },
    HideCard { test: bool },
}

#[derive(Debug, Clone)]
pub struct Reminder {
    settings: Settings,
    phase: Phase,
    last_tick_ms: Option<u64>,
    test_due_ms: Option<u64>,
    test_card_shown: bool,
}

impl Reminder {
    /// 新建时总开关是关闭的。
    pub fn new(settings: Settings) -> Self {
        Self {
            settings: settings.clamped(),
            phase: Phase::Off,
            last_tick_ms: None,
            test_due_ms: None,
            test_card_shown: false,
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn is_enabled(&self) -> bool {
        self.phase != Phase::Off
    }

    /// 测试是否在倒计时或测试卡片显示中。
    pub fn test_pending(&self) -> bool {
        self.test_due_ms.is_some() || self.test_card_shown
    }

    /// 正式提醒的剩余时间（计时中 / 贪睡中才有）。
    pub fn remaining_ms(&self, now_ms: u64) -> Option<u64> {
        match self.phase {
            Phase::Counting { due_ms } | Phase::Snoozed { due_ms } => {
                Some(due_ms.saturating_sub(now_ms))
            }
            _ => None,
        }
    }

    /// 测试倒计时的剩余时间。
    pub fn test_remaining_ms(&self, now_ms: u64) -> Option<u64> {
        self.test_due_ms.map(|due| due.saturating_sub(now_ms))
    }

    fn restart(&mut self, now_ms: u64) {
        self.phase = Phase::Counting {
            due_ms: now_ms + self.settings.interval_ms(),
        };
    }

    /// 每秒调用一次。
    pub fn tick(&mut self, now_ms: u64, idle_secs: f64) -> Vec<Effect> {
        let mut fx = Vec::new();

        let woke = matches!(
            self.last_tick_ms,
            Some(last) if now_ms.saturating_sub(last) > SLEEP_GAP_MS
        );
        self.last_tick_ms = Some(now_ms);
        let idle = idle_secs >= self.settings.idle_threshold_secs();

        match self.phase {
            // 关闭时完全静默；卡片显示时保留卡片，不叠第二张。
            Phase::Off | Phase::CardShown => {}
            Phase::Counting { due_ms } | Phase::Snoozed { due_ms } => {
                if woke || idle {
                    // 人离开过（睡眠 / 空闲），视为已经活动过，从头计时。
                    self.restart(now_ms);
                } else if now_ms >= due_ms {
                    self.phase = Phase::CardShown;
                    fx.push(Effect::ShowCard { test: false });
                }
            }
        }

        if let Some(due) = self.test_due_ms
            && now_ms >= due
        {
            self.test_due_ms = None;
            self.test_card_shown = true;
            fx.push(Effect::ShowCard { test: true });
        }

        fx
    }

    /// 处理用户操作。
    pub fn handle(&mut self, cmd: Command, now_ms: u64) -> Vec<Effect> {
        let mut fx = Vec::new();
        match cmd {
            Command::Enable => {
                if self.phase == Phase::Off {
                    self.restart(now_ms);
                }
            }
            Command::Disable => {
                if self.phase == Phase::CardShown {
                    fx.push(Effect::HideCard { test: false });
                }
                self.phase = Phase::Off;
            }
            Command::GotUp => {
                if self.phase == Phase::CardShown {
                    self.restart(now_ms);
                    fx.push(Effect::HideCard { test: false });
                }
            }
            Command::Snooze => {
                if self.phase == Phase::CardShown {
                    self.phase = Phase::Snoozed {
                        due_ms: now_ms + self.settings.snooze_ms(),
                    };
                    fx.push(Effect::HideCard { test: false });
                }
            }
            Command::StartTest => {
                if !self.test_card_shown {
                    self.test_due_ms = Some(now_ms + TEST_DELAY_MS);
                }
            }
            Command::DismissTest => {
                if self.test_card_shown {
                    self.test_card_shown = false;
                    fx.push(Effect::HideCard { test: true });
                }
            }
            Command::UpdateSettings(settings) => {
                let settings = settings.clamped();
                let interval_changed = settings.interval_min != self.settings.interval_min;
                self.settings = settings;
                // 间隔变了且正在计时：按新间隔从头计时。
                if interval_changed && matches!(self.phase, Phase::Counting { .. }) {
                    self.restart(now_ms);
                }
            }
        }
        fx
    }
}

/// 毫秒 → `MM:SS`（向上取整到秒，60 分钟显示为 `60:00`）。
pub fn format_countdown(ms: u64) -> String {
    let secs = ms.div_ceil(SECOND_MS);
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_700_000_000_000;

    fn enabled() -> Reminder {
        let mut r = Reminder::new(Settings::default());
        r.tick(T0, 0.0);
        r.handle(Command::Enable, T0);
        r
    }

    /// 从 `from` 到 `to` 每秒 tick 一次，收集所有副作用。
    fn run(r: &mut Reminder, from: u64, to: u64, idle: f64) -> Vec<Effect> {
        let mut fx = Vec::new();
        let mut t = from;
        while t <= to {
            fx.extend(r.tick(t, idle));
            t += SECOND_MS;
        }
        fx
    }

    #[test]
    fn starts_off_and_silent() {
        let mut r = Reminder::new(Settings::default());
        assert_eq!(r.phase(), Phase::Off);
        assert!(run(&mut r, T0, T0 + 2 * 60 * MINUTE_MS / 60, 0.0).is_empty());
        assert_eq!(r.remaining_ms(T0), None);
    }

    #[test]
    fn enable_counts_down_and_shows_card() {
        let mut r = enabled();
        assert_eq!(r.remaining_ms(T0), Some(30 * MINUTE_MS));
        let due = T0 + 30 * MINUTE_MS;
        assert!(run(&mut r, T0 + SECOND_MS, due - SECOND_MS, 0.0).is_empty());
        assert_eq!(r.tick(due, 0.0), vec![Effect::ShowCard { test: false }]);
        assert_eq!(r.phase(), Phase::CardShown);
    }

    #[test]
    fn card_stays_and_does_not_stack() {
        let mut r = enabled();
        let due = T0 + 30 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, due, 0.0);
        // 卡片显示期间离开（空闲 + 睡眠）：卡片保留，也不再弹第二张。
        assert!(r.tick(due + SECOND_MS, 10_000.0).is_empty());
        assert!(r.tick(due + 10 * MINUTE_MS, 0.0).is_empty());
        assert_eq!(r.phase(), Phase::CardShown);
    }

    #[test]
    fn got_up_restarts_full_interval() {
        let mut r = enabled();
        let due = T0 + 30 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, due, 0.0);
        let now = due + 30 * SECOND_MS;
        assert_eq!(
            r.handle(Command::GotUp, now),
            vec![Effect::HideCard { test: false }]
        );
        assert_eq!(r.remaining_ms(now), Some(30 * MINUTE_MS));
    }

    #[test]
    fn snooze_then_card_again() {
        let mut r = enabled();
        let due = T0 + 30 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, due, 0.0);
        assert_eq!(
            r.handle(Command::Snooze, due),
            vec![Effect::HideCard { test: false }]
        );
        assert_eq!(r.phase(), Phase::Snoozed { due_ms: due + 5 * MINUTE_MS });
        let fx = run(&mut r, due + SECOND_MS, due + 5 * MINUTE_MS, 0.0);
        assert_eq!(fx, vec![Effect::ShowCard { test: false }]);
        // 下一轮从点「我起来了」那一刻算起。
        let now = due + 6 * MINUTE_MS;
        r.handle(Command::GotUp, now);
        assert_eq!(r.remaining_ms(now), Some(30 * MINUTE_MS));
    }

    #[test]
    fn buttons_ignored_without_card() {
        let mut r = enabled();
        assert!(r.handle(Command::GotUp, T0 + MINUTE_MS).is_empty());
        assert!(r.handle(Command::Snooze, T0 + MINUTE_MS).is_empty());
        assert_eq!(r.remaining_ms(T0 + MINUTE_MS), Some(29 * MINUTE_MS));
    }

    #[test]
    fn idle_resets_countdown() {
        let mut r = enabled();
        let t = T0 + 20 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, t, 0.0);
        assert_eq!(r.remaining_ms(t), Some(10 * MINUTE_MS));
        // 空闲 4 分 59 秒：不重置
        r.tick(t + SECOND_MS, 299.0);
        assert_eq!(r.remaining_ms(t + SECOND_MS), Some(10 * MINUTE_MS - SECOND_MS));
        // 空闲满 5 分钟：重置
        r.tick(t + 2 * SECOND_MS, 300.0);
        assert_eq!(r.remaining_ms(t + 2 * SECOND_MS), Some(30 * MINUTE_MS));
    }

    #[test]
    fn sleep_gap_resets_even_if_due_passed() {
        let mut r = enabled();
        // 睡了 2 小时，到期时刻早已过去：不弹卡，从头计时。
        let wake = T0 + 120 * MINUTE_MS;
        assert!(r.tick(wake, 0.0).is_empty());
        assert_eq!(r.remaining_ms(wake), Some(30 * MINUTE_MS));
    }

    #[test]
    fn idle_resets_snooze_too() {
        let mut r = enabled();
        let due = T0 + 30 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, due, 0.0);
        r.handle(Command::Snooze, due);
        r.tick(due + SECOND_MS, 600.0);
        assert_eq!(r.phase(), Phase::Counting { due_ms: due + SECOND_MS + 30 * MINUTE_MS });
    }

    #[test]
    fn disable_hides_card_and_goes_silent() {
        let mut r = enabled();
        let due = T0 + 30 * MINUTE_MS;
        run(&mut r, T0 + SECOND_MS, due, 0.0);
        assert_eq!(
            r.handle(Command::Disable, due),
            vec![Effect::HideCard { test: false }]
        );
        assert_eq!(r.phase(), Phase::Off);
        assert!(run(&mut r, due + SECOND_MS, due + 60 * SECOND_MS, 9999.0).is_empty());
    }

    #[test]
    fn test_card_works_while_off_and_is_independent() {
        let mut r = Reminder::new(Settings::default());
        r.tick(T0, 0.0);
        r.handle(Command::StartTest, T0);
        assert!(r.test_pending());
        assert!(run(&mut r, T0 + SECOND_MS, T0 + 4 * SECOND_MS, 0.0).is_empty());
        assert_eq!(
            r.tick(T0 + 5 * SECOND_MS, 0.0),
            vec![Effect::ShowCard { test: true }]
        );
        assert_eq!(
            r.handle(Command::DismissTest, T0 + 6 * SECOND_MS),
            vec![Effect::HideCard { test: true }]
        );
        assert!(!r.test_pending());
        assert_eq!(r.phase(), Phase::Off);
    }

    #[test]
    fn test_card_does_not_touch_real_countdown() {
        let mut r = enabled();
        r.handle(Command::StartTest, T0);
        run(&mut r, T0 + SECOND_MS, T0 + 5 * SECOND_MS, 0.0);
        r.handle(Command::DismissTest, T0 + 6 * SECOND_MS);
        assert_eq!(
            r.remaining_ms(T0 + 6 * SECOND_MS),
            Some(30 * MINUTE_MS - 6 * SECOND_MS)
        );
    }

    #[test]
    fn update_settings_clamps_and_restarts() {
        let mut r = enabled();
        let now = T0 + 10 * MINUTE_MS;
        r.handle(
            Command::UpdateSettings(Settings {
                interval_min: 0,
                snooze_min: 99,
                idle_threshold_min: 5,
            }),
            now,
        );
        assert_eq!(r.settings().interval_min, 1);
        assert_eq!(r.settings().snooze_min, 30);
        assert_eq!(r.remaining_ms(now), Some(MINUTE_MS));
    }

    #[test]
    fn format_countdown_rounds_up() {
        assert_eq!(format_countdown(0), "00:00");
        assert_eq!(format_countdown(1), "00:01");
        assert_eq!(format_countdown(59_001), "01:00");
        assert_eq!(format_countdown(45 * MINUTE_MS), "45:00");
        assert_eq!(format_countdown(60 * MINUTE_MS), "60:00");
    }
}
