use once_cell::sync::Lazy;
use scraper::{ElementRef, Html, Selector};
use serde::Serialize;

use crate::constants::URL;

use super::utils::{safe_attr_content, safe_select, safe_text_content};
use super::{FromElement, FromHtml};

// Pre-compiled selectors to avoid unwrap() calls
static SELECTOR_META_OG_URL: Lazy<Selector> =
    Lazy::new(|| Selector::parse("meta[property='og:url']").expect("Valid CSS selector"));
static SELECTOR_MAINTABLE: Lazy<Selector> =
    Lazy::new(|| Selector::parse(".maintable").expect("Valid CSS selector"));
static SELECTOR_MAINTABLE_TR: Lazy<Selector> =
    Lazy::new(|| Selector::parse(".maintable tr").expect("Valid CSS selector"));
static SELECTOR_TD: Lazy<Selector> =
    Lazy::new(|| Selector::parse("td").expect("Valid CSS selector"));
static SELECTOR_TD_CHILD_1_A: Lazy<Selector> =
    Lazy::new(|| Selector::parse("td:nth-child(1)>a").expect("Valid CSS selector"));
static SELECTOR_TD_CHILD_2: Lazy<Selector> =
    Lazy::new(|| Selector::parse("td:nth-child(2)").expect("Valid CSS selector"));
static SELECTOR_TD_CHILD_3_A: Lazy<Selector> =
    Lazy::new(|| Selector::parse("td:nth-child(3)>a").expect("Valid CSS selector"));

#[derive(Serialize)]
pub struct Archive {
    id: String,
    title: String,
    age: String,
    format: String,
}

impl FromElement for Archive {
    fn from_element(parent: &ElementRef) -> Result<Self, String> {
        let id_link = safe_select(parent, &SELECTOR_TD_CHILD_1_A);
        let id = safe_attr_content(id_link, "href").replace("/", "");
        let id = id.split('?').next().unwrap_or(&id).to_string();

        let title = safe_text_content(id_link);

        let age = safe_text_content(safe_select(parent, &SELECTOR_TD_CHILD_2));

        let format_link = safe_select(parent, &SELECTOR_TD_CHILD_3_A);
        let format = safe_attr_content(format_link, "href").replace("/archive/", "");
        let format = if format.is_empty() {
            "text".to_string()
        } else {
            format
        };

        Ok(Archive {
            id,
            title,
            age,
            format,
        })
    }
}

#[derive(Serialize)]
pub struct ArchivePage {
    format: Option<String>,
    archives: Vec<Archive>,
}

impl FromHtml for ArchivePage {
    fn from_html(dom: &Html) -> Result<Self, String> {
        let meta_element = dom.select(&SELECTOR_META_OG_URL).next();
        let format = none_if_empty(
            safe_attr_content(meta_element, "content")
                .replace(&format!("{URL}/archive"), "")
                .replace("/", ""),
        );

        let archives = match dom.select(&SELECTOR_MAINTABLE).next() {
            Some(_) => dom
                .select(&SELECTOR_MAINTABLE_TR)
                .filter(|row| safe_select(row, &SELECTOR_TD).is_some())
                .map(|row| Archive::from_element(&row))
                .collect::<Result<Vec<Archive>, String>>()?,
            None => Vec::new(),
        };

        Ok(ArchivePage { format, archives })
    }
}

fn none_if_empty(string: String) -> Option<String> {
    if string.is_empty() {
        None
    } else {
        Some(string)
    }
}

#[cfg(test)]
mod tests {
    use scraper::{Html, Selector};

    use super::*;

    #[test]
    fn test_parse_archive_from_wrapped_rows() {
        let dom = Html::parse_document(
            r#"
            <html>
                <body>
                    <table class="maintable">
                        <tbody>
                            <div data-key="1">
                                <tr>
                                    <td><a href="/abcd1234?source=archive">Test paste</a></td>
                                    <td>21 days ago</td>
                                    <td><a href="/archive/css">CSS</a></td>
                                </tr>
                            </div>
                        </tbody>
                    </table>
                </body>
            </html>
        "#,
        );

        let archive = ArchivePage::from_html(&dom).unwrap();

        assert_eq!(archive.archives.len(), 1);
        assert_eq!(archive.archives[0].id, "abcd1234");
        assert_eq!(archive.archives[0].title, "Test paste");
        assert_eq!(archive.archives[0].format, "css");
    }

    #[test]
    fn test_parse_archive_with_missing_elements() {
        // Test Archive::from_element with missing elements
        let dom = Html::parse_document(
            r#"
            <html>
            <body>
            <table>
            <tbody>
            <tr>
                <td></td>
                <td></td>
                <td></td>
            </tr>
            </tbody>
            </table>
            </body>
            </html>
        "#,
        );

        let element = dom.select(&Selector::parse("tr").unwrap()).next().unwrap();

        let archive = Archive::from_element(&element).expect("Should not error");

        // Should not panic and should return default values
        assert_eq!(archive.id, "");
        assert_eq!(archive.title, "");
        assert_eq!(archive.age, "");
        assert_eq!(archive.format, "text");
    }

    #[test]
    fn test_parse_archive_page_with_missing_table() {
        // Test ArchivePage::from_html with missing .archive-table
        let dom = Html::parse_document(
            r#"
            <html>
                <head>
                    <meta property="og:url" content="https://pastebin.com/archive">
                </head>
                <body>
                    <div>No archive table here</div>
                </body>
            </html>
        "#,
        );

        let archive_page = ArchivePage::from_html(&dom).expect("Should not error");

        // Should not panic and should return empty archives
        assert_eq!(archive_page.format, None);
        assert_eq!(archive_page.archives.len(), 0);
    }

    #[test]
    fn test_parse_archive_page_with_missing_meta() {
        // Test ArchivePage::from_html with missing meta tag
        let dom = Html::parse_document(
            r#"
            <html>
                <body>
                    <div class="archive-table">
                        <table class="maintable">
                            <tbody>
                                <tr><th>Header</th></tr>
                            </tbody>
                        </table>
                    </div>
                </body>
            </html>
        "#,
        );

        let archive_page = ArchivePage::from_html(&dom).expect("Should not error");

        // Should not panic
        assert_eq!(archive_page.format, None);
    }
}
