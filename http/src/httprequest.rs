use std::collections::HashMap;

#[derive(Debug)]
pub struct HttpRequest {
    pub method: Method,
    pub version: Version,
    pub resource: Resource,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl From<String> for HttpRequest {
    fn from(req: String) -> Self {
        let mut parsed_method = Method::Uninitialized;
        let mut parsed_version = Version::Uninitialized;
        let mut parsed_resource = Resource::Path(String::from(""));
        let mut parsed_headers = HashMap::new();
        let mut parsed_body = "";

        for line in req.lines() {
            if line.to_lowercase().contains("http") {
                let (method, resource, version) = process_req_line(line);
                parsed_method = method;
                parsed_resource = resource;
                parsed_version = version;
            } else if line.contains(":") {
                let (key, value) = process_header_line(line);
                parsed_headers.insert(key, value);
            } else if line.len() != 0 {
                parsed_body = line;
            }
        }

        HttpRequest { 
            method: parsed_method, 
            version: parsed_version, 
            resource: parsed_resource, 
            headers: parsed_headers, 
            body: parsed_body.to_string() 
        }
    }
    
}

fn process_req_line(line: &str) -> (Method, Resource, Version) {
    let mut words = line.split_whitespace();
    let method = words.next().unwrap();
    let resource = words.next().unwrap().to_string();
    let version = words.next().unwrap();

    (
        method.into(), 
        Resource::Path(resource), 
        version.into()
    )
}

fn process_header_line(line: &str) -> (String, String) {
    let mut items = line.split(":");
    let mut key = String::from("");
    let mut value = String::from("");

    if let Some(k) = items.next() {
        key = k.to_string();
    }
    if let Some(v) = items.next() {
        value = v.to_string();
    }

    (key, value)
}

#[derive(Debug, PartialEq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Patch,
    Uninitialized,
}

impl From<&str> for Method {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "get" => Method::Get,
            "post" => Method::Post,
            "put" => Method::Put,
            "delete" => Method::Delete,
            "patch" => Method::Patch,
            _ => Method::Uninitialized,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Version {
    V1_1,
    V2_0,
    Uninitialized,
}

impl From<&str> for Version {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "http/1.1" => Version::V1_1,
            _ => Version::Uninitialized,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Resource {
    Path(String)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_method_into() {
        let m: Method = "GET".into();
        assert_eq!(Method::Get, m);
    }

    #[test]
    fn test_version_into() {
        let v: Version = "HTTP/1.1".into();
        assert_eq!(v, Version::V1_1);
    }

    #[test]
    fn test_read_http() {
        let s = String::from("GET /greeting HTTP/1.1\r\nHost: localhost:3000\r\nUser-Agent: curl/7.64.1\r\nAccept: */*\r\n\r\n");
        
        let http_request: HttpRequest = s.into();

        let mut headers_expected: HashMap<String, String> = HashMap::new();
        headers_expected.insert("Host".into(), " localhost".into());
        headers_expected.insert("User-Agent".into(), " curl/7.64.1".into());
        headers_expected.insert("Accept".into(), " */*".into());
                
        assert_eq!(Method::Get, http_request.method);
        assert_eq!(Version::V1_1, http_request.version);
        assert_eq!(Resource::Path("/greeting".to_string()), http_request.resource);
        assert_eq!(headers_expected, http_request.headers);
    }
}