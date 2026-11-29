use chrono::{DateTime, NaiveDateTime};
use scraper::{ElementRef, Html};

pub mod archive;
pub mod paste;
pub mod user;
pub mod utils;

pub trait FromHtml {
    fn from_html(dom: &Html) -> Result<Self, String>
    where
        Self: Sized;
}

pub trait FromElement {
    fn from_element(parent: &ElementRef) -> Result<Self, String>
    where
        Self: Sized;
}

pub fn parse_date(date: &str) -> Result<i64, String> {
    let date = date.trim();

    let parsed_date = if let Some(marker) = date.find(" of") {
        let start_index = marker
            .checked_sub(2)
            .ok_or_else(|| format!("Invalid date format: {}", date))?;
        let end_index = start_index + 5;

        if end_index > date.len() {
            return Err(format!("Date string too short: {}", date));
        }

        format!("{}{}", &date[..start_index], &date[end_index..])
    } else {
        date.to_owned()
    };

    let parsed_date = normalize_timezone(&parsed_date);

    let mut last_error = None;
    for format in [
        "%A %e %B %Y %r %z",
        "%A %e %B %Y %I:%M:%S %p %z",
        "%A %e %B %Y %H:%M:%S %z",
        "%e %B %Y %r %z",
        "%e %B %Y %I:%M:%S %p %z",
    ] {
        match DateTime::parse_from_str(&parsed_date, format) {
            Ok(dt) => return Ok(dt.timestamp()),
            Err(e) => last_error = Some(e),
        }
    }

    for format in [
        "%A %e %B %Y %r",
        "%A %e %B %Y %I:%M:%S %p",
        "%A %e %B %Y %H:%M:%S",
        "%e %B %Y %r",
        "%e %B %Y %I:%M:%S %p",
    ] {
        match NaiveDateTime::parse_from_str(&parsed_date, format) {
            Ok(dt) => return Ok(dt.and_utc().timestamp()),
            Err(e) => last_error = Some(e),
        }
    }

    Err(format!(
        "Failed to parse date '{}': {}",
        parsed_date,
        last_error
            .map(|e| e.to_string())
            .unwrap_or_else(|| "unknown date format".to_string())
    ))
}

pub fn parse_date_or_default(date: &str) -> i64 {
    parse_date(date).unwrap_or_else(|error| {
        eprintln!("Failed to parse date '{}': {}", date, error);
        0
    })
}

fn normalize_timezone(date: &str) -> String {
    let mut parts: Vec<String> = date.split_whitespace().map(str::to_owned).collect();

    if let Some(last) = parts.last_mut()
        && let Some(offset) = timezone_offset(last)
    {
        *last = offset.to_owned();
    }

    parts.join(" ")
}

fn timezone_offset(timezone: &str) -> Option<&'static str> {
    match timezone.to_ascii_uppercase().as_str() {
        "UTC" | "GMT" => Some("+0000"),
        "CDT" => Some("-0500"),
        "CST" => Some("-0600"),
        "EDT" => Some("-0400"),
        "EST" => Some("-0500"),
        "MDT" => Some("-0600"),
        "MST" => Some("-0700"),
        "PDT" => Some("-0700"),
        "PST" => Some("-0800"),
        "AKDT" => Some("-0800"),
        "AKST" => Some("-0900"),
        "HST" => Some("-1000"),
        "BST" => Some("+0100"),
        "CET" => Some("+0100"),
        "CEST" => Some("+0200"),
        "JST" => Some("+0900"),
        "AEST" => Some("+1000"),
        "AEDT" => Some("+1100"),
        "NZST" => Some("+1200"),
        "NZDT" => Some("+1300"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cdt_date() {
        assert_eq!(
            parse_date("Thursday 2nd of May 2024 10:05:29 AM CDT").unwrap(),
            1714662329
        );
    }

    #[test]
    fn parses_utc_date() {
        assert_eq!(
            parse_date("Sunday 29th of November 2026 11:21:00 AM UTC").unwrap(),
            1795951260
        );
    }

    #[test]
    fn parses_date_without_timezone() {
        assert!(parse_date("Sunday 29th of November 2026 11:21:00 AM").is_ok());
    }
}
