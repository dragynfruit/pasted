use byte_unit::{Byte, UnitType};
use chrono::DateTime;
use once_cell::sync::Lazy;
use std::{env, process};
use tera::{Error, Kwargs, State, Tera, Value};

pub static BANNER: Lazy<String> = Lazy::new(|| env::var("BANNER").unwrap_or_default());

#[cfg(feature = "include_templates")]
use include_dir::include_dir;

pub static TEMPLATES: Lazy<Tera> = Lazy::new(|| {
    #[cfg(feature = "include_templates")]
    let tera = {
        let dir = include_dir!("templates");
        let mut tera = Tera::default();

        register_custom(&mut tera);

        let templates = dir
            .files()
            .filter_map(|file| {
                let name = file.path().to_str()?;
                let content = std::str::from_utf8(file.contents()).ok()?;
                Some((name, content))
            })
            .collect::<Vec<_>>();

        match tera.add_raw_templates(templates) {
            Ok(_) => tera,
            Err(e) => {
                println!("Parsing error(s): {}", e);
                process::exit(1);
            }
        }
    };

    #[cfg(not(feature = "include_templates"))]
    let tera = {
        let mut tera = Tera::new();
        register_custom(&mut tera);

        if let Err(e) = tera.load_from_glob("templates/**/*") {
            println!("Parsing error(s): {}", e);
            process::exit(1);
        }
        tera
    };

    tera
});

fn register_custom(tera: &mut Tera) {
    tera.register_filter("format_date", format_date);
    tera.register_filter("format_date_user", format_date_user);
    tera.register_filter("format_bytes", format_bytes);
    tera.register_function("get_banner", get_banner);
}

fn format_date_string(value: i64) -> Option<String> {
    DateTime::from_timestamp(value, 0).map(|dt| dt.to_rfc3339())
}

fn format_date(value: i64, _: Kwargs, _: &State) -> Result<Value, Error> {
    format_date_string(value)
        .map(Value::from)
        .ok_or_else(|| Error::message("Invalid timestamp value"))
}

fn format_date_user_string(value: i64) -> Option<String> {
    DateTime::from_timestamp(value, 0).map(|dt| dt.format("%D %r %Z").to_string())
}

fn format_date_user(value: i64, _: Kwargs, _: &State) -> Result<Value, Error> {
    format_date_user_string(value)
        .map(Value::from)
        .ok_or_else(|| Error::message("Invalid timestamp value"))
}

fn format_bytes_string(value: u64) -> String {
    format!(
        "{:#}",
        Byte::from_u64(value).get_appropriate_unit(UnitType::Decimal)
    )
}

fn format_bytes(value: u64, _: Kwargs, _: &State) -> Result<Value, Error> {
    Ok(Value::from(format_bytes_string(value)))
}

fn get_banner(_: Kwargs, _: &State) -> Result<Value, Error> {
    Ok(Value::from(BANNER.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_date() {
        assert_eq!(
            format_date_string(1618033988).as_deref(),
            Some("2021-04-10T05:53:08+00:00")
        );
    }

    #[test]
    fn test_format_date_user() {
        assert_eq!(
            format_date_user_string(1618033988).as_deref(),
            Some("04/10/21 05:53:08 AM UTC")
        );
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes_string(147483647), "147.483647 MB");
    }
}
