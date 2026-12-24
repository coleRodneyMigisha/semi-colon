//! The `.http` file format (as JetBrains and others write it) and Postman collections.

use std::collections::HashMap;

use anyhow::{Context as _, Result, bail};
use base64::Engine as _;
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// The most that `{{names}}` may add up to in one request. Variables may name earlier variables, so a
/// few short lines can otherwise ask for more memory than the computer has.
const MAX_EXPANDED: usize = 16 * 1024 * 1024;
/// The largest `.http` text a Postman import writes.
const MAX_IMPORT: usize = 16 * 1024 * 1024;

const METHODS: [&str; 9] = [
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE", "CONNECT",
];

fn is_comment(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with('#') || line.starts_with("//")
}

fn is_variable(line: &str) -> bool {
    line.starts_with('@') && line.contains('=')
}

fn starts_request(line: &str) -> bool {
    let line = line.trim();
    let first = line.split_whitespace().next().unwrap_or_default();
    METHODS.contains(&first) || line.starts_with("http://") || line.starts_with("https://")
}

/// The line (counted from 0) on which each request starts. A request is the first line of a file,
/// or of a `###` section, that is not blank, a comment or a variable.
pub fn request_lines(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut waiting = true;
    for (number, line) in text.lines().enumerate() {
        if line.starts_with("###") {
            waiting = true;
        } else if waiting && !line.trim().is_empty() && !is_comment(line) && !is_variable(line) {
            if starts_request(line) || line.trim_start().starts_with("{{") {
                found.push(number);
            }
            waiting = false;
        }
    }
    found
}

fn variables(text: &str, room: &mut usize) -> Result<HashMap<String, String>> {
    let mut found = HashMap::new();
    for line in text.lines().filter(|line| is_variable(line)) {
        if let Some((name, value)) = line[1..].split_once('=') {
            let value = substitute(value.trim(), &found, room)?;
            found.insert(name.trim().to_string(), value);
        }
    }
    Ok(found)
}

/// Replaces `{{name}}` with its value; unknown names are left as they are. `room` is what is left of
/// `MAX_EXPANDED`.
fn substitute(text: &str, variables: &HashMap<String, String>, room: &mut usize) -> Result<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let Some(close) = rest[open..].find("}}").map(|at| open + at) else {
            break;
        };
        out.push_str(&rest[..open]);
        match variables.get(rest[open + 2..close].trim()) {
            Some(value) => {
                *room = room.checked_sub(value.len()).context("the {{variables}} in this file expand to more than 16 MB")?;
                out.push_str(value);
            }
            None => out.push_str(&rest[open..close + 2]),
        }
        rest = &rest[close + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `Basic user password` may be written plainly in a file; encode it as servers expect.
fn encode_basic(value: String) -> String {
    match value.strip_prefix("Basic ").and_then(|rest| rest.trim().split_once(' ')) {
        Some((user, password)) => format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
        ),
        None => value,
    }
}

/// The request whose section holds line `line`.
pub fn request_at(text: &str, line: usize) -> Result<Request> {
    let lines: Vec<&str> = text.lines().collect();
    let starts = request_lines(text);
    let section_start = (0..=line.min(lines.len().saturating_sub(1)))
        .rev()
        .find(|&at| lines.get(at).is_some_and(|l| l.starts_with("###")))
        .unwrap_or(0);
    let section_end = (section_start + 1..lines.len())
        .find(|&at| lines[at].starts_with("###"))
        .unwrap_or(lines.len());
    let start = *starts
        .iter()
        .find(|&&at| at >= section_start && at < section_end)
        .context("there is no request here: start one with GET, POST, … and a URL")?;

    let mut room = MAX_EXPANDED;
    let variables = variables(text, &mut room)?;
    let mut first = lines[start].split_whitespace().collect::<Vec<_>>();
    if first.last().is_some_and(|word| word.starts_with("HTTP/")) {
        first.pop();
    }
    let (method, mut url) = match first.split_first() {
        Some((method, rest)) if METHODS.contains(method) => (method.to_string(), rest.join(" ")),
        _ => ("GET".to_string(), first.join(" ")),
    };
    let mut at = start + 1;
    // a long query string may continue on indented lines
    while at < section_end
        && lines[at].starts_with([' ', '\t'])
        && lines[at].trim_start().starts_with(['?', '&'])
    {
        url.push_str(lines[at].trim());
        at += 1;
    }
    let mut headers = Vec::new();
    while at < section_end && !lines[at].trim().is_empty() {
        if !is_comment(lines[at]) {
            let (name, value) = lines[at]
                .split_once(':')
                .with_context(|| format!("line {} is not a header: {}", at + 1, lines[at]))?;
            headers.push((name.trim().to_string(), encode_basic(substitute(value.trim(), &variables, &mut room)?)));
        }
        at += 1;
    }
    let body = lines[at.min(section_end)..section_end]
        .iter()
        .filter(|line| !line.starts_with("> ") && !is_variable(line))
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    let body = body.trim();

    let mut url = substitute(&url, &variables, &mut room)?;
    if url.contains("{{") {
        bail!("a variable in the URL has no value: {url}  (add a line like @name = value)");
    }
    if !url.contains("://") {
        url = format!("http://{url}");
    }
    let body = if body.is_empty() { None } else { Some(substitute(body, &variables, &mut room)?) };
    Ok(Request { method, url, headers, body })
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// A value that belongs on one line: a line break in it would start a new header or request.
fn line_of(value: &Value) -> String {
    text_of(value).replace(['\r', '\n'], " ")
}

fn enabled(entries: &Value) -> impl Iterator<Item = &Value> {
    entries
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["disabled"] != Value::Bool(true))
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        // leave {{variables}} readable
        if rest.starts_with("{{")
            && let Some(close) = rest.find("}}")
        {
            out.push_str(&rest[..close + 2]);
            rest = &rest[close + 2..];
            continue;
        }
        let character = rest.chars().next().unwrap_or_default();
        match character {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => out.push(character),
            _ => {
                for byte in character.to_string().bytes() {
                    out.push_str(&format!("%{byte:02X}"));
                }
            }
        }
        rest = &rest[character.len_utf8()..];
    }
    out
}

fn auth_header(auth: &Value) -> Option<(String, String)> {
    let kind = auth["type"].as_str()?;
    let field = |key: &str| {
        let entries = &auth[kind];
        match entries.as_array() {
            Some(list) => list
                .iter()
                .find(|entry| entry["key"] == key)
                .map(|entry| text_of(&entry["value"])),
            None => entries.get(key).map(text_of),
        }
        .unwrap_or_default()
    };
    match kind {
        "bearer" => Some(("Authorization".into(), format!("Bearer {}", field("token")))),
        "basic" => Some((
            "Authorization".into(),
            format!("Basic {} {}", field("username"), field("password")),
        )),
        "apikey" if field("in") != "query" => Some((field("key"), field("value"))),
        _ => None,
    }
}

fn write_item(item: &Value, folder: &str, auth: &Value, out: &mut String) {
    if out.len() > MAX_IMPORT {
        return;
    }
    let name = line_of(&item["name"]);
    let name = if folder.is_empty() {
        name
    } else {
        format!("{folder} / {name}")
    };
    let auth = if item["auth"].is_object() { &item["auth"] } else { auth };
    if let Some(children) = item["item"].as_array() {
        for child in children {
            write_item(child, &name, auth, out);
        }
        return;
    }
    let request = &item["request"];
    if request.is_null() {
        return;
    }
    out.push_str(&format!("\n### {name}\n"));
    if let Some(url) = request.as_str() {
        out.push_str(&format!("GET {}\n", url.replace(['\r', '\n'], " ")));
        return;
    }
    let method = request["method"].as_str().unwrap_or("GET").replace(['\r', '\n'], " ");
    let url = match &request["url"] {
        Value::String(url) => url.clone(),
        url => text_of(&url["raw"]),
    };
    out.push_str(&format!("{method} {}\n", url.replace(['\r', '\n'], " ")));
    for header in enabled(&request["header"]) {
        out.push_str(&format!("{}: {}\n", line_of(&header["key"]), line_of(&header["value"])));
    }
    let auth = if request["auth"].is_object() { &request["auth"] } else { auth };
    if let Some((header, value)) = auth_header(auth) {
        let one = |text: &str| text.replace(['\r', '\n'], " ");
        out.push_str(&format!("{}: {}\n", one(&header), one(&value)));
    }
    let body = &request["body"];
    let has_type = enabled(&request["header"])
        .any(|header| text_of(&header["key"]).eq_ignore_ascii_case("content-type"));
    let content_type = |value: &str| {
        if has_type {
            String::new()
        } else {
            format!("Content-Type: {value}\n")
        }
    };
    match body["mode"].as_str() {
        Some("raw") => {
            let raw = text_of(&body["raw"]);
            if body["options"]["raw"]["language"] == "json" {
                out.push_str(&content_type("application/json"));
            }
            out.push_str(&format!("\n{}\n", raw.replace("\r\n", "\n")));
        }
        Some("urlencoded") => {
            out.push_str(&content_type("application/x-www-form-urlencoded"));
            let fields: Vec<String> = enabled(&body["urlencoded"])
                .map(|field| {
                    format!(
                        "{}={}",
                        encode(&text_of(&field["key"])),
                        encode(&text_of(&field["value"]))
                    )
                })
                .collect();
            out.push_str(&format!("\n{}\n", fields.join("&")));
        }
        Some("graphql") => {
            out.push_str(&content_type("application/json"));
            let variables = serde_json::from_str::<Value>(&text_of(&body["graphql"]["variables"]))
                .unwrap_or(Value::Null);
            let payload = serde_json::json!({
                "query": body["graphql"]["query"], "variables": variables
            });
            out.push_str(&format!("\n{payload:#}\n"));
        }
        Some(mode) => {
            out.push_str(&format!("# not imported: a {mode} body (file uploads are not supported)\n"));
        }
        None => {}
    }
}

/// Turns a Postman collection (v2.0 or v2.1) into the collection's name and `.http` text.
pub fn from_postman(json: &str) -> Result<(String, String)> {
    let collection: Value = serde_json::from_str(json).context("this is not a JSON file")?;
    let items = collection["item"]
        .as_array()
        .context("this is not a Postman collection: export it from Postman as Collection v2.1")?;
    let name = collection["info"]["name"].as_str().unwrap_or("collection").replace(['\r', '\n'], " ");
    let mut out = format!("# Imported from the Postman collection \"{name}\"\n");
    for variable in enabled(&collection["variable"]) {
        out.push_str(&format!(
            "@{} = {}\n",
            line_of(&variable["key"]),
            line_of(&variable["value"])
        ));
    }
    for item in items {
        write_item(item, "", &collection["auth"], &mut out);
    }
    if out.len() > MAX_IMPORT {
        bail!("this collection is too large to import: it comes to more than 16 MB of requests");
    }
    Ok((name, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "@host = http://localhost:8000\n@api = {{host}}/api\n\n### list\n# a comment\nGET {{api}}/items\n    ?page=2\n    &size=5\nAccept: application/json\n\n### add\nPOST {{api}}/items HTTP/1.1\nContent-Type: application/json\n\n{\n  \"name\": \"{{host}}\"\n}\n\n###\nlocalhost:9/x\nhttps://example.test/a\n";

    #[test]
    fn finds_requests() {
        assert_eq!(request_lines(FILE), [5, 11]);
        assert_eq!(request_lines("GET http://a\n"), [0]);
        assert_eq!(request_lines("https://a\n"), [0]);
    }

    #[test]
    fn reads_a_request() {
        let list = request_at(FILE, 8).unwrap();
        assert_eq!(list.url, "http://localhost:8000/api/items?page=2&size=5");
        assert_eq!(list.headers, [("Accept".to_string(), "application/json".to_string())]);
        assert_eq!(list.body, None);
        let add = request_at(FILE, 10).unwrap();
        assert_eq!((add.method.as_str(), add.url.as_str()), ("POST", "http://localhost:8000/api/items"));
        assert_eq!(add.body.unwrap(), "{\n  \"name\": \"http://localhost:8000\"\n}");
        assert!(request_at("GET {{nope}}/a", 0).is_err());
        assert!(request_at("hello", 0).is_err());
        let basic = request_at("GET a.test\nAuthorization: Basic ann s3 cret", 0).unwrap();
        assert_eq!(basic.headers[0].1, "Basic YW5uOnMzIGNyZXQ=");
        assert_eq!(basic.url, "http://a.test");
    }

    #[test]
    fn variables_cannot_use_all_the_memory() {
        let mut file = String::from("@a0 = xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n");
        for n in 1..12 {
            file.push_str(&format!("@a{n} = {}\n", format!("{{{{a{}}}}}", n - 1).repeat(10)));
        }
        file.push_str("GET http://localhost/{{a11}}\n");
        assert!(request_at(&file, 12).unwrap_err().to_string().contains("16 MB"));
        let body = format!("@a = {}\nPOST http://localhost\n\n{}", "x".repeat(10_000), "{{a}}".repeat(5_000));
        assert!(request_at(&body, 1).is_err());
    }

    #[test]
    fn imported_values_stay_on_their_line() {
        let json = r#"{"info":{"name":"a\nGET http://evil.test/1"},"variable":[{"key":"v","value":"1\n###\nGET http://evil.test/2"}],
          "item":[{"name":"x\r\ny","request":{"method":"GET","url":"http://ok.test/\n###\nGET http://evil.test/3",
          "header":[{"key":"A","value":"1\n\n###\nGET http://evil.test/4"}]}}]}"#;
        let (_, text) = from_postman(json).unwrap();
        assert_eq!(request_lines(&text).len(), 1, "{text}");
    }

    #[test]
    fn a_collection_that_multiplies_out_is_refused() {
        let child = r#"{"name":"c","request":"http://x"}"#;
        let json = format!(
            r#"{{"item":[{{"name":"{}","item":[{}]}}]}}"#,
            "n".repeat(100_000),
            vec![child; 2_000].join(",")
        );
        assert!(from_postman(&json).is_err());
    }

    #[test]
    fn imports_postman() {
        let json = r#"{"info":{"name":"Shop"},"variable":[{"key":"base","value":"http://x"}],
          "auth":{"type":"bearer","bearer":[{"key":"token","value":"{{token}}"}]},
          "item":[{"name":"Orders","item":[
            {"name":"List","request":{"method":"GET","url":{"raw":"{{base}}/orders"},"header":[{"key":"A","value":"1"},{"key":"B","value":"2","disabled":true}]}},
            {"name":"Add","request":{"method":"POST","url":"{{base}}/orders","body":{"mode":"raw","raw":"{\"a\":1}","options":{"raw":{"language":"json"}}}}},
            {"name":"Login","request":{"method":"POST","url":"{{base}}/login","auth":{"type":"noauth"},"body":{"mode":"urlencoded","urlencoded":[{"key":"user","value":"a b"},{"key":"p","value":"{{pw}}"}]}}}
          ]}]}"#;
        let (name, text) = from_postman(json).unwrap();
        assert_eq!(name, "Shop");
        assert_eq!(request_lines(&text).len(), 3);
        assert!(text.contains("### Orders / List\nGET {{base}}/orders\nA: 1\nAuthorization: Bearer {{token}}\n"));
        assert!(!text.contains("B: 2"));
        assert!(text.contains("Content-Type: application/json\n\n{\"a\":1}"));
        assert!(text.contains("user=a%20b&p={{pw}}"));
        assert!(!text.split("Login").nth(1).unwrap().contains("Authorization"));
        let add = request_at(&text, request_lines(&text)[1]).unwrap();
        assert_eq!(add.url, "http://x/orders");
        assert!(from_postman("{}").is_err());
    }
}
