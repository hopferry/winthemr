//! Turning values into text.
use super::{DateTime, Kind, Value};

/// Month and weekday names in the user's language.
#[derive(Debug, Clone, PartialEq)]
pub struct Names {
    /// Monday first.
    pub days: [String; 7],
    pub days_short: [String; 7],
    pub months: [String; 12],
    pub months_short: [String; 12],
    pub am_pm: [String; 2],
}
impl Default for Names {
    fn default() -> Self {
        let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        let months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        Self { days: days.map(Into::into), days_short: days.map(|d| d[..3].into()), months: months.map(Into::into),
            months_short: months.map(|m| m[..3].into()), am_pm: ["AM".into(), "PM".into()] }
    }
}

enum Token<'a> { Field(char, usize), Text(&'a str) }

/// Splits `HH:mm 'uur'` into runs of one letter, quoted text and punctuation.
fn tokens(format: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut rest = format;
    while let Some(first) = rest.chars().next() {
        if first == '\'' {
            let body = &rest[1..];
            let end = body.find('\'').unwrap_or(body.len());
            // Two quotes in a row are a real apostrophe.
            out.push(Token::Text(if end == 0 { "'" } else { &body[..end] }));
            rest = body.get(end + 1..).unwrap_or("");
        } else if first.is_ascii_alphabetic() {
            let count = rest.chars().take_while(|&c| c == first).count();
            out.push(Token::Field(first, count));
            rest = &rest[count..];
        } else {
            out.push(Token::Text(&rest[..first.len_utf8()]));
            rest = &rest[first.len_utf8()..];
        }
    }
    out
}

fn date_field(t: &DateTime, field: char, count: usize, names: &Names) -> Option<String> {
    let number = |n: u32| if count == 1 { n.to_string() } else { format!("{n:02}") };
    let hour12 = (t.hour + 11) % 12 + 1;
    let half = &names.am_pm[usize::from(t.hour >= 12)];
    Some(match (field, count) {
        ('H', 1 | 2) => number(t.hour),
        ('h', 1 | 2) => number(hour12),
        ('m', 1 | 2) => number(t.minute),
        ('s', 1 | 2) => number(t.second),
        ('t', 1) => half.chars().take(1).collect(),
        ('t', 2) => half.clone(),
        ('d', 1 | 2) => number(t.day),
        ('d', 3) => names.days_short[t.weekday()].clone(),
        ('d', 4) => names.days[t.weekday()].clone(),
        ('M', 1 | 2) => number(t.month),
        ('M', 3) => names.months_short[t.month as usize - 1].clone(),
        ('M', 4) => names.months[t.month as usize - 1].clone(),
        ('y', 2) => format!("{:02}", t.year.rem_euclid(100)),
        ('y', 4) => format!("{:04}", t.year),
        ('w', 1 | 2) => number(t.iso_week()),
        _ => return None,
    })
}

/// The largest unit used takes everything above it: `m:ss` shows 75:00.
fn duration(seconds: f64, format: &str) -> String {
    let total = seconds.max(0.0) as u64;
    let parts = tokens(format);
    let has = |unit| parts.iter().any(|t| matches!(t, Token::Field(f, _) if *f == unit));
    let (days, hours, minutes) = (has('d'), has('h'), has('m'));
    parts.iter().map(|token| match token {
        Token::Text(text) => (*text).to_string(),
        Token::Field(field, count) => {
            let n = match field {
                'd' => total / 86_400,
                'h' => total / 3600 % if days { 24 } else { u64::MAX },
                'm' => total / 60 % if hours { 60 } else if days { 1440 } else { u64::MAX },
                _ => total % if minutes { 60 } else if hours { 3600 } else if days { 86_400 } else { u64::MAX },
            };
            format!("{n:0count$}")
        }
    }).collect()
}

/// 1024 based, like Explorer.
fn bytes(n: f64) -> String {
    let mut n = n.max(0.0);
    let mut unit = 0;
    while n >= 999.5 && unit < 5 { n /= 1024.0; unit += 1; }
    let digits = usize::from(unit > 0 && n < 99.95);
    format!("{n:.digits$} {}", ["B", "KB", "MB", "GB", "TB", "PB"][unit])
}

fn number(n: f64, format: &str) -> Option<String> {
    let (whole, decimals) = format.split_once('.').unwrap_or((format, ""));
    let zeros = |s: &str| s.len() <= 6 && s.bytes().all(|b| b == b'0');
    if whole.is_empty() || !zeros(whole) || !zeros(decimals) { return None; }
    let digits = decimals.len();
    let width = whole.len() + if digits > 0 { digits + 1 } else { 0 };
    let text = format!("{:0width$.digits$}", n.abs());
    let negative = n < 0.0 && text.bytes().any(|b| b.is_ascii_digit() && b != b'0');
    Some(if negative { format!("-{text}") } else { text })
}

fn text(value: &str, format: &str) -> Option<String> {
    Some(match format {
        "upper" => value.to_uppercase(),
        "lower" => value.to_lowercase(),
        _ => {
            let limit: usize = format.strip_prefix("cut")?.parse().ok().filter(|n| (1..=999).contains(n))?;
            if value.chars().count() <= limit { return Some(value.into()); }
            let kept: String = value.chars().take(limit - 1).collect();
            format!("{}…", kept.trim_end())
        }
    })
}

/// Whether a format makes sense for a kind of value.
pub(super) fn fits(kind: Kind, format: &str) -> bool {
    let fields_ok = |allowed: &str, max: usize| tokens(format).iter().all(|t| match t {
        Token::Field(field, count) => allowed.contains(*field) && *count <= max, Token::Text(_) => true });
    match kind {
        Kind::Text => text("", format).is_some(),
        Kind::Number => number(0.0, format).is_some(),
        Kind::Bytes => matches!(format, "size" | "rate") || number(0.0, format).is_some(),
        Kind::Bool => format.contains('/'),
        Kind::Time => {
            let any = DateTime { year: 2000, month: 1, day: 1, hour: 0, minute: 0, second: 0, offset: 0 };
            tokens(format).iter().all(|t| match t {
                Token::Field(field, count) => date_field(&any, *field, *count, &Names::default()).is_some(), Token::Text(_) => true })
        }
        Kind::Duration => fields_ok("dhms", 2),
        Kind::Any => true,
    }
}

pub(super) fn show(value: &Value, format: Option<&str>, names: &Names) -> String {
    let format = format.unwrap_or("");
    match value {
        Value::Text(s) => text(s, format).unwrap_or_else(|| s.clone()),
        Value::Number(n) if !n.is_finite() => String::new(),
        Value::Number(n) => match format {
            "size" => bytes(*n),
            "rate" => format!("{}/s", bytes(*n)),
            _ => number(*n, format).unwrap_or_else(|| {
                // One decimal at most, and none when it adds nothing.
                let short = format!("{n:.1}");
                let short = short.strip_suffix(".0").unwrap_or(&short);
                if short == "-0" { "0".into() } else { short.into() }
            }),
        },
        Value::Bool(on) => match format.split_once('/') {
            Some((yes, no)) => if *on { yes } else { no }.into(),
            None => on.to_string(),
        },
        Value::Time(t) => tokens(if format.is_empty() { "HH:mm" } else { format }).iter().map(|token| match token {
            Token::Text(text) => (*text).to_string(),
            Token::Field(field, count) => date_field(t, *field, *count, names).unwrap_or_else(|| field.to_string().repeat(*count)),
        }).collect(),
        Value::Duration(seconds) => duration(*seconds, if format.is_empty() { "h:mm:ss" } else { format }),
    }
}
