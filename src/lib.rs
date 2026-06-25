// Copyright 2025 Junseop Weon

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at

//     http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

pub enum Protocol {
    HTTP0_9,
    HTTP1_0,
    HTTP1_1,
}

pub struct RequestMessage {
    // Request
    method: Option<Method>,
    path: String,
    query: std::collections::HashMap<String, String>,
    protocol: Option<Protocol>,
    // Header
    header: std::collections::HashMap<String, String>,
    // Body
    content_length: usize,
    body: Vec<u8>,
}

impl RequestMessage {
    pub fn new() -> Self {
        Self { method: None, path: String::new(), query: std::collections::HashMap::new(), protocol: None, header: std::collections::HashMap::new(), content_length: 0, body: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.method = None;
        self.path.clear();
        self.protocol = None;
        self.header.clear();
        self.content_length = 0;
        self.body.clear();
    }

    pub fn read(&mut self, message: Vec<u8>) -> std::io::Result<usize> {
        // Split lines
        let mut lines = Vec::new();
        let mut start = 0;
        let mut end;
        let mut eoh = false;
        for (index, char) in message.iter().enumerate() {
            if *char == b'\n' {
                if 0 < index && message[index - 1] == b'\r' {
                    // CRLF
                    end = index - 1;
                } else {
                    // LF
                    end = index
                }
                if start == end {
                    // end of header
                    eoh = true;
                    start = index + 1;
                    break;
                }
                lines.push(message[start..end].to_owned());
                start = index + 1;
            }
        }
        if eoh == false {
            // 헤더가 길이 제한을 초과한 경우
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let mut lines_iter = lines.iter();
        // Request
        if let Some(line) = lines_iter.next() {
            let line = String::from_utf8_lossy(line).to_string();
            let mut request = line.split_ascii_whitespace();
            // Method
            if let Some(method) = request.next() {
                self.method = match method.to_ascii_uppercase().as_str() {
                    "GET" => Some(Method::Get),
                    "POST" => Some(Method::Post),
                    "PUT" => Some(Method::Put),
                    "DELETE" => Some(Method::Delete),
                    _ => None,
                }
            } else {
                self.method = None;
            }
            // Path
            if let Some(path) = request.next() {
                let mut split = path.split(['?', '&']);
                if let Some(path) = split.next() {
                    self.path = path.to_owned();
                }
                for query in split {
                    for (index, char) in query.bytes().enumerate() {
                        if char == b'=' {
                            let key = String::from_utf8_lossy(&query.as_bytes()[..index]).to_string();
                            let value = String::from_utf8_lossy(&query.as_bytes()[index + 1..]).to_string();
                            self.query.insert(key, value);
                        }
                    }
                }
            }
            // Protocol
            if let Some(protocol) = request.next() {
                self.protocol = match protocol.to_ascii_uppercase().as_str() {
                    "HTTP/0.9" => Some(Protocol::HTTP0_9),
                    "HTTP/1.0" => Some(Protocol::HTTP1_0),
                    "HTTP/1.1" => Some(Protocol::HTTP1_1),
                    _ => None,
                }
            } else {
                self.protocol = None;
            }
        }
        if self.method.is_none() || self.path.is_empty() || self.protocol.is_none() {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        // Header
        let mut content_length = 0;
        for line in lines_iter {
            for (index, char) in line.iter().enumerate() {
                if *char == b':' && index + 1 < line.len() && line[index + 1] == b' ' {
                    let key = String::from_utf8_lossy(&line[..index]).to_string();
                    let value = String::from_utf8_lossy(&line[index + 2..]).to_string();
                    if key == "Content-Length" {
                        content_length = value.parse::<usize>().unwrap_or(0);
                    }
                    self.header.insert(key, value);
                }
            }
        }
        // Body
        if 0 < content_length {
            self.content_length = content_length;
            self.body = message[start..].to_owned();
        }
        Ok(content_length - self.body.len())
    }

    pub fn add_body(&mut self, message: Vec<u8>) -> usize {
        self.body.extend(message);
        if self.body.len() < self.content_length {
            self.content_length - self.body.len()
        } else {
            0
        }
    }

    pub fn get_method(&self) -> Option<&Method> {
        self.method.as_ref()
    }

    pub fn get_path(&self) -> &str {
        &self.path
    }

    pub fn get_query_value(&self, key: &str) -> Option<&String> {
        self.query.get(key)
    }

    pub fn get_header(&self, key: &str) -> Option<&String> {
        self.header.get(key)
    }

    pub fn get_body(&self) -> &[u8] {
        &self.body
    }
}

pub enum Status {
    Ok, // 200
    Created, // 201
    NoContent, // 204
    MovedPermanently, // 301
    NotModified, // 304
    BadRequest, // 400
    Unauthorized, // 401
    Forbidden, // 403
    NotFound, // 404
    Conflict, // 409
    InternalServerError, // 500
}

pub struct ResponseMessage {
    protocol: Vec<u8>,
    status: Vec<u8>,
    header: std::collections::HashMap<Vec<u8>, Vec<u8>>,
    body: Vec<u8>,
}

impl ResponseMessage {
    pub fn new() -> ResponseMessage {
        ResponseMessage {
            protocol: Vec::new(),
            status: Vec::new(),
            header: std::collections::HashMap::new(),
            body: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.protocol.clear();
        self.status.clear();
        self.header.clear();
        self.body.clear();
    }

    pub fn set_protocol(&mut self, protocol: Protocol) {
        // HTTP/1.0부터 응답 헤더를 보낼 수 있다
        match protocol {
            Protocol::HTTP0_9 => {},
            Protocol::HTTP1_0 => self.protocol = b"HTTP/1.0".to_vec(),
            Protocol::HTTP1_1 => self.protocol = b"HTTP/1.1".to_vec(),
        };
    }

    pub fn set_status(&mut self, status: Status) {
        self.status = match status {
            Status::Ok => b"200 OK".to_vec(),
            Status::Created => b"201 Created".to_vec(),
            Status::NoContent => b"204 No Content".to_vec(),
            Status::MovedPermanently => b"301 MovedPermanently".to_vec(),
            Status::NotModified => b"304 Not Modified".to_vec(),
            Status::BadRequest => b"400 Bad Request".to_vec(),
            Status::Unauthorized => b"401 Unauthorized".to_vec(),
            Status::Forbidden => b"403 Forbidden".to_vec(),
            Status::NotFound => b"404 Not Found".to_vec(),
            Status::Conflict => b"409 Conflict".to_vec(),
            Status::InternalServerError => b"500 Internal Server Error".to_vec(),
        }
    }

    pub fn set_header(&mut self, header: Vec<u8>, value: Vec<u8>) {
        self.header.insert(header, value);
    }

    pub fn set_body(&mut self, body: Vec<u8>) {
        self.header.insert(b"Content-Length".into(), body.len().to_string().into());
        self.body = body;
    }
    pub fn is_empty(&self) -> bool {
        self.protocol.is_empty() && self.status.is_empty() && self.header.is_empty() && self.body.is_empty()
    }

    pub fn to_vec(&self) -> Vec<u8> {
        // Calculate Message Length
        let mut message_len = self.protocol.len() + self.status.len() + 3;
        for (header, value) in &self.header {
            message_len += header.len() + value.len() + 4;
        }
        message_len += 2 + self.body.len();
        let mut message = Vec::with_capacity(message_len);
        // Request
        for chr in &self.protocol {
            message.push(*chr);
        }
        message.push(b' ');
        for chr in &self.status {
            message.push(*chr);
        }
        message.push(b'\r');
        message.push(b'\n');
        // Header
        for (header, value) in &self.header {
            for chr in header {
                message.push(*chr);
            }
            message.push(b':');
            message.push(b' ');
            for chr in value {
                message.push(*chr);
            }
            message.push(b'\r');
            message.push(b'\n');
        }
        message.push(b'\r');
        message.push(b'\n');
        // Body
        for chr in &self.body {
            message.push(*chr);
        }
        message
    }
}