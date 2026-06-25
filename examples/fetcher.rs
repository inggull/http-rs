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

use std::io::{Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("{{ip}}:{{port}} > ");
    std::io::stdout().flush()?;
    let mut addr = String::new();
    std::io::stdin().read_line(&mut addr)?;
    let listener = std::net::TcpListener::bind(addr.trim_end())?;
    for stream in listener.incoming() {
        if let Ok(tcp_stream) = stream {
            request_handle(tcp_stream)?;
        }
    }
    Ok(())
}

fn request_handle(mut tcp_stream: std::net::TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = [0u8; 4096];
    let mut read_len;
    let mut request_message = http::RequestMessage::new();
    let mut response_message = http::ResponseMessage::new();
    read_len = tcp_stream.read(&mut buf)?;
    if read_len == 0 {
        // EOF
        return Ok(());
    }
    // First read
    if let Ok(mut pend_len) = request_message.read(buf[0..read_len].to_vec()) {
        while 0 < pend_len {
            read_len = tcp_stream.read(&mut buf)?;
            pend_len = request_message.add_body(buf[0..read_len].to_vec());
        }
        let path = [".", request_message.get_path()].concat();
        match std::fs::read(&path) {
            Ok(content) => {
                // OK
                response_message.set_status(http::Status::Ok);
                // 본문을 추가한다
                if let Some(extension) = get_file_extension(&path) {
                    match extension {
                        "txt" => response_message.set_header("Content-Type".into(), "text/plain".into()),
                        "html" => response_message.set_header("Content-Type".into(), "text/html".into()),
                        "css" => response_message.set_header("Content-Type".into(), "text/css".into()),
                        "js" => response_message.set_header("Content-Type".into(), "application/javascript".into()),
                        "wasm" => response_message.set_header("Content-Type".into(), "application/wasm".into()),
                        "zip" => response_message.set_header("Content-Type".into(), "application/zip".into()),
                        "pdf" => response_message.set_header("Content-Type".into(), "application/pdf".into()),
                        "ico" => response_message.set_header("Content-Type".into(), "image/x-icon".into()),
                        "png" => response_message.set_header("Content-Type".into(), "image/png".into()),
                        "jpg" | "jpeg" => response_message.set_header("Content-Type".into(), "image/jpeg".into()),
                        "gif" => response_message.set_header("Content-Type".into(), "image/gif".into()),
                        "svg" => response_message.set_header("Content-Type".into(), "image/svg+xml".into()),
                        "mp3" => response_message.set_header("Content-Type".into(), "audio/mpeg".into()),
                        "mp4" => response_message.set_header("Content-Type".into(), "video/mp4".into()),
                        _ => (),
                    }
                }
                response_message.set_body(content);
            }
            Err(_) => {
                // Not Found
                response_message.set_status(http::Status::NotFound);
            }
        }
    } else {
        // 헤더가 불완전하거나 4096 바이트를 초과한 경우
        // Bad Request
        response_message.set_status(http::Status::BadRequest);
    }
    response_message.set_protocol(http::Protocol::HTTP1_1);
    response_message.set_header("Connection".into(), "close".into());
    tcp_stream.write_all(&response_message.to_vec())?;
    tcp_stream.flush()?;
    // 우아한 종료
    tcp_stream.shutdown(std::net::Shutdown::Both)?;
    Ok(())
}

fn get_file_extension(path: &str) -> Option<&str> {
    if let Some(index) = path.chars().rev().position(|char| char == '.') {
        Some(&path[path.len() - index..])
    } else {
        None
    }
}