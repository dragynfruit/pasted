use scraper::{ElementRef, Selector};

/// Helper function to safely get text content from an element
pub fn safe_text_content(element: Option<ElementRef>) -> String {
    element
        .map(|e| e.text().collect::<String>().trim().to_owned())
        .unwrap_or_default()
}

/// Helper function to safely get an attribute from an element
pub fn safe_attr_content(element: Option<ElementRef>, attr: &str) -> String {
    element
        .and_then(|el| el.value().attr(attr))
        .unwrap_or_default()
        .to_owned()
}

/// Helper function to safely select the first element matching a selector
pub fn safe_select<'a>(parent: &'a ElementRef, selector: &Selector) -> Option<ElementRef<'a>> {
    parent.select(selector).next()
}

/// Helper function to safely parse a number from text with a default fallback
pub fn safe_parse_number<T: std::str::FromStr>(text: &str) -> T
where
    T: Default,
{
    text.trim().replace(",", "").parse().unwrap_or_default()
}
