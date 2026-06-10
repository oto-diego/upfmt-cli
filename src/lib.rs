use std::fmt;

pub const SECONDS_PER_MINUTE: u64 = 60;
pub const SECONDS_PER_HOUR: u64 = 3_600;
pub const SECONDS_PER_DAY: u64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Uptime {
    pub total_seconds: u64,
    pub days: u64,
    pub hours: u64,
    pub minutes: u64,
}

impl Uptime {
    pub fn from_secs(total_seconds: u64) -> Self {
        let days = total_seconds / SECONDS_PER_DAY;
        let after_days = total_seconds % SECONDS_PER_DAY;
        let hours = after_days / SECONDS_PER_HOUR;
        let after_hours = after_days % SECONDS_PER_HOUR;
        let minutes = after_hours / SECONDS_PER_MINUTE;
        Self {
            total_seconds,
            days,
            hours,
            minutes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    InvalidChar(char),
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "value is empty"),
            Self::InvalidChar(ch) => write!(f, "invalid character {ch:?}"),
            Self::Overflow => write!(f, "value does not fit in u64"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_seconds(input: &str) -> Result<u64, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut value: u64 = 0;
    for ch in trimmed.chars() {
        let digit = ch.to_digit(10).ok_or(ParseError::InvalidChar(ch))?;
        let digit = digit as u64;
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(digit))
            .ok_or(ParseError::Overflow)?;
    }
    Ok(value)
}

pub fn format_compact(total_seconds: u64) -> String {
    let uptime = Uptime::from_secs(total_seconds);
    format!("{}d {}h {}m", uptime.days, uptime.hours, uptime.minutes)
}

pub fn format_verbose(total_seconds: u64) -> String {
    let uptime = Uptime::from_secs(total_seconds);
    format!(
        "{}, {}, {}",
        plural(uptime.days, "day"),
        plural(uptime.hours, "hour"),
        plural(uptime.minutes, "minute")
    )
}

fn plural(value: u64, unit: &str) -> String {
    if value == 1 {
        format!("{value} {unit}")
    } else {
        format!("{value} {unit}s")
    }
}

pub fn format_csv_header() -> &'static str {
    "seconds,days,hours,minutes"
}

pub fn format_csv_row(total_seconds: u64) -> String {
    let uptime = Uptime::from_secs(total_seconds);
    format!(
        "{},{},{},{}",
        uptime.total_seconds, uptime.days, uptime.hours, uptime.minutes
    )
}
