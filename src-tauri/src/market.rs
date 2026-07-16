use std::sync::atomic::{AtomicI64, Ordering};

use time::{Date, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset, Weekday};

const NO_PAUSE: i64 = i64::MIN;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarketPhase {
    Active { started_at: i64, ends_at: i64 },
    Closed { next_open: i64 },
}

pub struct SnapshotRefreshGate {
    pause_until: AtomicI64,
}

impl Default for SnapshotRefreshGate {
    fn default() -> Self {
        Self {
            pause_until: AtomicI64::new(NO_PAUSE),
        }
    }
}

impl SnapshotRefreshGate {
    pub fn should_refresh(&self, now: i64) -> bool {
        now >= self.pause_until.load(Ordering::Acquire)
    }

    pub fn record_complete_snapshot(&self, now: i64, latest_quote_timestamp: Option<i64>) {
        let Some(latest_quote_timestamp) = latest_quote_timestamp.filter(|value| *value > 0) else {
            self.resume();
            return;
        };

        let pause_until = match market_phase(now) {
            MarketPhase::Closed { next_open } => next_open,
            MarketPhase::Active {
                started_at,
                ends_at,
            } if latest_quote_timestamp < started_at => ends_at,
            MarketPhase::Active { .. } => NO_PAUSE,
        };
        self.pause_until.store(pause_until, Ordering::Release);
    }

    pub fn record_live_quote(&self, now: i64, quote_timestamp: Option<i64>) {
        let pause_until = match (
            market_phase(now),
            quote_timestamp.filter(|value| *value > 0),
        ) {
            (MarketPhase::Closed { next_open }, Some(_)) => next_open,
            _ => NO_PAUSE,
        };
        self.pause_until.store(pause_until, Ordering::Release);
    }

    pub fn resume(&self) {
        self.pause_until.store(NO_PAUSE, Ordering::Release);
    }
}

pub fn now_unix() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn market_phase(now: i64) -> MarketPhase {
    let offset = china_offset();
    let local = OffsetDateTime::from_unix_timestamp(now)
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
        .to_offset(offset);
    let date = local.date();
    let current = local.time();

    if is_weekend(date) {
        return MarketPhase::Closed {
            next_open: at(next_weekday(date), 9, 15),
        };
    }

    let opening_auction = time(9, 15);
    let opening_auction_end = time(9, 25);
    let morning_open = time(9, 30);
    let morning_close = time(11, 30);
    let afternoon_open = time(13, 0);
    let market_close = time(15, 0);

    if current < opening_auction {
        MarketPhase::Closed {
            next_open: at(date, 9, 15),
        }
    } else if current < opening_auction_end {
        MarketPhase::Active {
            started_at: at(date, 9, 15),
            ends_at: at(date, 9, 25),
        }
    } else if current < morning_open {
        MarketPhase::Closed {
            next_open: at(date, 9, 30),
        }
    } else if current < morning_close {
        MarketPhase::Active {
            started_at: at(date, 9, 30),
            ends_at: at(date, 11, 30),
        }
    } else if current < afternoon_open {
        MarketPhase::Closed {
            next_open: at(date, 13, 0),
        }
    } else if current < market_close {
        MarketPhase::Active {
            started_at: at(date, 13, 0),
            ends_at: at(date, 15, 0),
        }
    } else {
        MarketPhase::Closed {
            next_open: at(next_weekday(date), 9, 15),
        }
    }
}

fn china_offset() -> UtcOffset {
    UtcOffset::from_hms(8, 0, 0).expect("valid China Standard Time offset")
}

fn time(hour: u8, minute: u8) -> Time {
    Time::from_hms(hour, minute, 0).expect("valid market time")
}

fn at(date: Date, hour: u8, minute: u8) -> i64 {
    PrimitiveDateTime::new(date, time(hour, minute))
        .assume_offset(china_offset())
        .unix_timestamp()
}

fn is_weekend(date: Date) -> bool {
    matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday)
}

fn next_weekday(date: Date) -> Date {
    let mut next = date.next_day().expect("market date must have a next day");
    while is_weekend(next) {
        next = next.next_day().expect("market date must have a next day");
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Month;

    fn cst(year: i32, month: Month, day: u8, hour: u8, minute: u8) -> i64 {
        let date = Date::from_calendar_date(year, month, day).unwrap();
        at(date, hour, minute)
    }

    #[test]
    fn lunch_snapshot_pauses_until_afternoon_session() {
        let gate = SnapshotRefreshGate::default();
        let latest = cst(2026, Month::July, 17, 11, 30);

        gate.record_complete_snapshot(cst(2026, Month::July, 17, 11, 31), Some(latest));

        assert!(!gate.should_refresh(cst(2026, Month::July, 17, 12, 59)));
        assert!(gate.should_refresh(cst(2026, Month::July, 17, 13, 0)));
    }

    #[test]
    fn opening_auction_gap_pauses_until_continuous_trading() {
        let gate = SnapshotRefreshGate::default();
        let auction_close = cst(2026, Month::July, 17, 9, 25);

        gate.record_complete_snapshot(auction_close, Some(auction_close));

        assert!(!gate.should_refresh(cst(2026, Month::July, 17, 9, 29)));
        assert!(gate.should_refresh(cst(2026, Month::July, 17, 9, 30)));
    }

    #[test]
    fn after_close_snapshot_pauses_across_weekend() {
        let gate = SnapshotRefreshGate::default();
        let friday_close = cst(2026, Month::July, 17, 15, 0);

        gate.record_complete_snapshot(friday_close, Some(friday_close));

        assert!(!gate.should_refresh(cst(2026, Month::July, 18, 12, 0)));
        assert!(!gate.should_refresh(cst(2026, Month::July, 20, 9, 14)));
        assert!(gate.should_refresh(cst(2026, Month::July, 20, 9, 15)));
    }

    #[test]
    fn stale_quote_during_nominal_session_pauses_until_boundary() {
        let gate = SnapshotRefreshGate::default();
        let previous_close = cst(2026, Month::July, 17, 15, 0);

        gate.record_complete_snapshot(cst(2026, Month::July, 20, 9, 31), Some(previous_close));

        assert!(!gate.should_refresh(cst(2026, Month::July, 20, 11, 29)));
        assert!(gate.should_refresh(cst(2026, Month::July, 20, 11, 30)));
    }

    #[test]
    fn fresh_session_quote_keeps_periodic_refresh_enabled() {
        let gate = SnapshotRefreshGate::default();
        let current = cst(2026, Month::July, 20, 10, 0);

        gate.record_complete_snapshot(current, Some(current));

        assert!(gate.should_refresh(cst(2026, Month::July, 20, 10, 1)));
    }

    #[test]
    fn live_quote_resumes_a_paused_active_session() {
        let gate = SnapshotRefreshGate::default();
        let previous_close = cst(2026, Month::July, 17, 15, 0);
        let current = cst(2026, Month::July, 20, 9, 31);
        gate.record_complete_snapshot(current, Some(previous_close));
        assert!(!gate.should_refresh(current));

        gate.record_live_quote(current, Some(current));

        assert!(gate.should_refresh(current));
    }

    #[test]
    fn live_quote_during_closed_period_marks_data_complete() {
        let gate = SnapshotRefreshGate::default();
        let after_close = cst(2026, Month::July, 17, 15, 1);
        let closing_quote = cst(2026, Month::July, 17, 15, 0);

        gate.record_live_quote(after_close, Some(closing_quote));

        assert!(!gate.should_refresh(cst(2026, Month::July, 20, 9, 14)));
        assert!(gate.should_refresh(cst(2026, Month::July, 20, 9, 15)));
    }

    #[test]
    fn missing_timestamp_never_pauses_retries() {
        let gate = SnapshotRefreshGate::default();
        let after_close = cst(2026, Month::July, 17, 15, 1);

        gate.record_complete_snapshot(after_close, None);

        assert!(gate.should_refresh(after_close));
    }
}
