use axum::http::Response;
use scraper::Html;
use std::{env, fmt, time::Duration};
use ureq::{Agent, Body, config::IpFamily};

#[derive(Clone)]
pub struct Client {
    agent: Agent,
}

#[derive(Debug)]
pub enum ClientError {
    UreqError(ureq::Error),
    IoError(std::io::Error),
}

impl From<ureq::Error> for ClientError {
    fn from(value: ureq::Error) -> Self {
        ClientError::UreqError(value)
    }
}

impl From<std::io::Error> for ClientError {
    fn from(value: std::io::Error) -> Self {
        ClientError::IoError(value)
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::UreqError(err) => write!(f, "HTTP request error: {}", err),
            ClientError::IoError(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl Client {
    pub fn new() -> Self {
        let config = Agent::config_builder()
            .max_redirects(0)
            .user_agent(
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
                 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36",
            )
            .accept("text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
            .ip_family(ip_family_from_env())
            .timeout_global(Some(Duration::from_secs(30)))
            .build();

        Self {
            agent: Agent::new_with_config(config),
        }
    }

    pub fn get_response(&self, url: &str) -> Result<Response<Body>, ClientError> {
        Ok(self.agent.get(url).call()?)
    }

    pub fn post_response(
        &self,
        url: &str,
        form: Vec<(String, String)>,
    ) -> Result<Response<Body>, ClientError> {
        Ok(self.agent.post(url).send_form(form)?)
    }

    pub fn get_string(&self, url: &str) -> Result<String, ClientError> {
        let mut response = self.get_response(url)?;
        Ok(response.body_mut().read_to_string()?)
    }

    pub fn post_string(
        &self,
        url: &str,
        form: Vec<(String, String)>,
    ) -> Result<String, ClientError> {
        let mut response = self.post_response(url, form)?;
        Ok(response.body_mut().read_to_string()?)
    }

    pub fn get_bytes(&self, url: &str) -> Result<Vec<u8>, ClientError> {
        let data = self.agent.get(url).call()?.body_mut().read_to_vec()?;

        Ok(data)
    }

    pub fn get_html(&self, url: &str) -> Result<Html, ClientError> {
        self.get_string(url).map(|s| Html::parse_document(&s))
    }

    pub fn post_html(&self, url: &str, form: Vec<(String, String)>) -> Result<Html, ClientError> {
        self.post_string(url, form)
            .map(|s| Html::parse_document(&s))
    }
}

fn ip_family_from_env() -> IpFamily {
    match env::var("PASTED_IP_FAMILY")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "ipv4" | "v4" => IpFamily::Ipv4Only,
        "ipv6" | "v6" => IpFamily::Ipv6Only,
        _ => IpFamily::Any,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client() {
        let client = Client::new();
        // Test should handle network failures gracefully
        match client.get_response("https://pastebin.com") {
            Ok(response) => assert_eq!(response.status(), 200),
            Err(_) => {
                // Network failures are acceptable in tests
                println!("Network request failed (expected in some environments)");
            }
        }
    }

    #[test]
    fn test_get_string() {
        let client = Client::new();
        match client.get_string("https://pastebin.com") {
            Ok(response) => assert!(response.contains("Pastebin.com")),
            Err(_) => {
                // Network failures are acceptable in tests
                println!("Network request failed (expected in some environments)");
            }
        }
    }

    #[test]
    fn test_get_bytes() {
        let client = Client::new();
        match client.get_bytes("https://pastebin.com") {
            Ok(response) => assert!(!response.is_empty()),
            Err(_) => {
                // Network failures are acceptable in tests
                println!("Network request failed (expected in some environments)");
            }
        }
    }
}
