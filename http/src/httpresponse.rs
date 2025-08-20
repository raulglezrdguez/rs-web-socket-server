use std::collections::HashMap;
use std::io::{Result, Write};

#[derive(Debug, PartialEq, Clone)]
pub struct HttpResponse<'a> {
    pub version: &'a str,
    pub status_code: &'a str,
    pub status_text: &'a str,
    pub headers: Option<HashMap<&'a str, &'a str>>,
    pub body: Option<String>,
}

impl<'a> Default for HttpResponse<'a> {
    fn default() -> Self {
        HttpResponse {
            version: "HTTP/1.1".into(),
            status_code: "200".into(),
            status_text: "OK".into(),
            headers: None,
            body: None,
        }
    }
}

impl<'a> HttpResponse<'a> {
    pub fn new(status_code: &'a str, headers: Option<HashMap<&'a str, &'a str>>, body: Option<String>) -> Self {

        let mut http_response: HttpResponse<'a> = HttpResponse::default();

        if status_code != "200" {
            http_response.status_code = status_code.into();
            http_response.status_text = match status_code {
                "400" => "Bad Request".into(),
                "401" => "Unauthorized".into(),
                "403" => "Forbidden".into(),
                "404" => "Not Found".into(),
                "500" => "Internal Server Error".into(),
                _ => "Unknown Status".into(),
            };

        }

        http_response.headers = match &headers {
            Some(h) => Some(h.clone()),
            None => {
                let mut h: HashMap<&'a str, &'a str> = HashMap::new();
                h.insert("Content-Type", "text/plain");
                Some(h)
            },
        };

        http_response.body = body;

        http_response
    }

    pub fn new_html(status_code: &'a str, headers: Option<HashMap<&'a str, &'a str>>, body: Option<String>) -> Self {

        let mut http_response: HttpResponse<'a> = HttpResponse::default();

        if status_code != "200" {
            http_response.status_code = status_code.into();
            http_response.status_text = match status_code {
                "400" => "Bad Request".into(),
                "401" => "Unauthorized".into(),
                "403" => "Forbidden".into(),
                "404" => "Not Found".into(),
                "500" => "Internal Server Error".into(),
                _ => "Unknown Status".into(),
            };

        }

        http_response.headers = match &headers {
            Some(h) => Some(h.clone()),
            None => {
                let mut h: HashMap<&'a str, &'a str> = HashMap::new();
                h.insert("Content-Type", "text/html");
                Some(h)
            },
        };

        http_response.body = body;

        http_response
    }

    pub fn send_response(&self, stream: &mut impl Write) -> Result<()> {
        let res = self.clone();
        let response = String::from(res);
        write!(stream, "{}", response)?;
        // stream.write(&mut response.into_bytes()).unwrap();
        Ok(())
    }

    fn version(&self) -> &str {
        self.version
    }

    fn status_code(&self) -> &str {
        self.status_code
    }

    fn status_text(&self) -> &str {
        self.status_text
    }

    fn headers(&self) -> String {
        let map = self.headers.clone().unwrap();
        let mut headers_string = String::new();
        for (key, value) in map.iter() {
            headers_string.push_str(&format!("{}: {}\r\n", key, value));
        }
        headers_string
    }

    fn body(&self) -> &str {
        match &self.body {
            Some(b) => b.as_str(),
            None => "",
        }
    }

}

impl<'a> From<HttpResponse<'a>> for String {
    fn from(response: HttpResponse<'a>) -> Self {
        let res1 = response.clone();
        let body_length = res1.body().len();
        format!("{} {} {}\r\n{}Content-Length: {}\r\n\r\n{}", 
            res1.version(), 
            res1.status_code(), 
            res1.status_text(), 
            res1.headers(),
            body_length, 
            res1.body())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_response_default() {
        let response: HttpResponse = HttpResponse::default();
        assert_eq!(response.version, "HTTP/1.1");
        assert_eq!(response.status_code, "200");
        assert_eq!(response.status_text, "OK");
        assert!(response.headers.is_none());
        assert!(response.body.is_none());
    }

    #[test]
    fn test_http_response_new() {
        let mut headers: HashMap<&str, &str> = HashMap::new();
        headers.insert("Content-Type", "application/json");
        headers.insert("Content-Length", "123");
        let response = HttpResponse::new("404", Some(headers), Some("Not Found".into()));
        
        assert_eq!(response.version, "HTTP/1.1");
        assert_eq!(response.status_code, "404");
        assert_eq!(response.status_text, "Not Found");
        assert!(response.headers.is_some());
        assert_eq!(response.body, Some("Not Found".into()));
    }

    #[test]
    fn test_http_response_send() {
        let mut headers: HashMap<&str, &str> = HashMap::new();
        headers.insert("Content-Type", "text/plain");
        let response = HttpResponse::new("200", Some(headers), Some("Hello, World!".into()));

        let mut buffer = Vec::new();
        response.send_response(&mut buffer).unwrap();
        let response_string = String::from_utf8(buffer).unwrap();
        assert!(response_string.contains("HTTP/1.1 200 OK"));
        assert!(response_string.contains("Content-Type: text/plain"));
        assert!(response_string.contains("Content-Length: 13"));
        assert!(response_string.contains("Hello, World!"));
    }

    #[test]
    fn test_http_response_into_string() {
        let response = HttpResponse {
            version: "HTTP/1.1",
            status_code: "200",
            status_text: "OK",
            headers: {
                let mut headers: HashMap<&str, &str> = HashMap::new();
                headers.insert("Content-Type", "text/plain");
                Some(headers)
            },
            body: Some("Hello, World!".into()),
        };
        let response_actual: String = response.into();

        let response_expected = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 13\r\n\r\nHello, World!";

        assert_eq!(response_actual, response_expected);
    }

}