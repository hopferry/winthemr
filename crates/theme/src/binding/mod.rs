//! Widget bindings: `"CPU {cpu.percent:0}%"`. See docs/BINDINGS.md.
//!
//! This module is pure. The engine and the studio only say what values are
//! (`Lookup`); parsing, dates, countdowns and formatting all happen here, so a
//! widget reads the same in both.
mod date;
mod format;
mod sources;

pub use date::DateTime;
pub use format::Names;
pub use sources::{weather_kind, Kind, Refresh, SOURCES};

use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
    Time(DateTime),
    /// Seconds.
    Duration(f64),
}

/// Where live values come from.
pub trait Lookup {
    /// `None` when unknown, for example `media.title` with nothing playing.
    /// Only sources from the "Live" part of docs/BINDINGS.md are asked for;
    /// clock based ones are worked out from `now`.
    fn get(&self, source: &str) -> Option<Value>;
    /// Local time.
    fn now(&self) -> DateTime;
    /// Month and day names, English unless overridden.
    fn names(&self) -> Cow<'_, Names> { Cow::Owned(Names::default()) }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum BindingError {
    #[error("A {{ is missing its closing }}")]
    Unclosed,
    #[error("There is a }} without a {{ before it")]
    Unopened,
    #[error("Empty braces")]
    Empty,
    #[error("\"{0}\" is not something widgets can show")]
    UnknownSource(String),
    #[error("\"{0}\" is not a way to format this value")]
    BadFormat(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    /// `{!media.playing}`: true becomes false and the other way round.
    pub negated: bool,
    pub source: String,
    /// What follows `@`: a UTC offset, a date, or another source.
    pub argument: Option<String>,
    pub format: Option<String>,
    pub fallback: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Part { Text(String), Binding(Binding) }

/// A parsed string. Parse once, render often.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Template { pub parts: Vec<Part> }

impl Template {
    /// `{{` and `}}` stand for real braces.
    pub fn parse(text: &str) -> Result<Self, BindingError> {
        let mut parts = Vec::new();
        let mut plain = String::new();
        let mut rest = text;
        while let Some(at) = rest.find(['{', '}']) {
            plain.push_str(&rest[..at]);
            let brace = &rest[at..at + 1];
            rest = &rest[at + 1..];
            if let Some(after) = rest.strip_prefix(brace) {
                plain.push_str(brace);
                rest = after;
            } else if brace == "}" {
                return Err(BindingError::Unopened);
            } else {
                let end = rest.find('}').ok_or(BindingError::Unclosed)?;
                if rest[..end].contains('{') { return Err(BindingError::Unclosed); }
                if !plain.is_empty() { parts.push(Part::Text(std::mem::take(&mut plain))); }
                parts.push(Part::Binding(Binding::parse(&rest[..end])?));
                rest = &rest[end + 1..];
            }
        }
        plain.push_str(rest);
        if !plain.is_empty() { parts.push(Part::Text(plain)); }
        Ok(Self { parts })
    }

    /// Shows broken text as it was typed, so a mistake is visible, not fatal.
    pub fn parse_or_plain(text: &str) -> Self {
        Self::parse(text).unwrap_or_else(|_| Self { parts: vec![Part::Text(text.into())] })
    }

    pub fn render(&self, lookup: &dyn Lookup) -> String {
        self.parts.iter().map(|part| match part {
            Part::Text(text) => text.clone(),
            Part::Binding(binding) => binding.render(lookup),
        }).collect()
    }

    /// For gauges and graphs. A lone binding is used at full precision.
    pub fn number(&self, lookup: &dyn Lookup) -> Option<f64> {
        if let [Part::Binding(binding)] = self.parts.as_slice() {
            match binding.value(lookup) {
                Some(Value::Number(n) | Value::Duration(n)) => return Some(n).filter(|n| n.is_finite()),
                Some(Value::Bool(on)) => return Some(if on { 100.0 } else { 0.0 }),
                _ => {}
            }
        }
        self.render(lookup).trim().trim_end_matches('%').parse().ok().filter(|n: &f64| n.is_finite())
    }

    /// For `Layer::visible`: empty, `0` and `false` hide the layer.
    pub fn is_on(&self, lookup: &dyn Lookup) -> bool {
        !matches!(self.render(lookup).trim(), "" | "0" | "false")
    }

    /// Every source this reads, including ones after `@`.
    pub fn sources(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().filter_map(|part| match part { Part::Binding(b) => Some(b), Part::Text(_) => None })
            .flat_map(|b| [Some(b.source.as_str()), b.argument.as_deref().filter(|a| sources::is_known(a))]).flatten()
    }

    /// How often the text can change, so nothing is redrawn without need.
    pub fn refresh(&self) -> Refresh {
        self.parts.iter().map(|part| match part { Part::Binding(b) => b.refresh(), Part::Text(_) => Refresh::Never })
            .max().unwrap_or(Refresh::Never)
    }
}

impl Binding {
    fn parse(inner: &str) -> Result<Self, BindingError> {
        let (body, fallback) = match inner.split_once('|') {
            Some((body, fallback)) => (body, Some(fallback.to_string())),
            None => (inner, None),
        };
        let (body, format) = match body.split_once(':') {
            Some((body, format)) => (body, Some(format.to_string()).filter(|f| !f.is_empty())),
            None => (body, None),
        };
        let (body, negated) = match body.trim().strip_prefix('!') { Some(rest) => (rest, true), None => (body.trim(), false) };
        let (source, argument) = match body.split_once('@') {
            Some((source, argument)) => (source.trim(), Some(argument.trim().to_string())),
            None => (body.trim(), None),
        };
        if source.is_empty() { return Err(BindingError::Empty); }
        let binding = Self { negated, source: source.into(), argument, format, fallback };
        binding.check()?;
        Ok(binding)
    }

    fn check(&self) -> Result<(), BindingError> {
        let kind = sources::kind(&self.source).ok_or_else(|| BindingError::UnknownSource(self.source.clone()))?;
        if let Some(argument) = &self.argument {
            if !sources::argument_fits(&self.source, argument) {
                return Err(BindingError::UnknownSource(format!("{}@{argument}", self.source)));
            }
        }
        match &self.format {
            Some(f) if !format::fits(kind, f) => Err(BindingError::BadFormat(f.clone())),
            _ => Ok(()),
        }
    }

    pub fn value(&self, lookup: &dyn Lookup) -> Option<Value> {
        let value = sources::value(&self.source, self.argument.as_deref(), lookup);
        if !self.negated { return value; }
        Some(Value::Bool(match value {
            None => true,
            Some(Value::Bool(on)) => !on,
            Some(other) => matches!(format::show(&other, None, &lookup.names()).as_str(), "" | "0" | "false"),
        }))
    }

    pub fn render(&self, lookup: &dyn Lookup) -> String {
        let shown = self.value(lookup).map(|v| format::show(&v, self.format.as_deref(), &lookup.names()));
        shown.filter(|s| !s.is_empty()).or_else(|| self.fallback.clone()).unwrap_or_default()
    }

    fn refresh(&self) -> Refresh {
        sources::refresh(&self.source, self.format.as_deref())
    }
}

#[cfg(test)]
mod tests;
