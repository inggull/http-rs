# http-rs

HTTP 요청과 응답을 다루는 러스트 라이브러리 입니다.

## Example

```rust
pub fn request_handle(mut tcp_stream: std::net::TcpStream) -> Result<(), Box<dyn std::error::Error>> {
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
        match std::fs::read(request_message.get_path()) {
            Ok(content) => {
                // OK
                response_message.set_status(http::Status::Ok);
                // 본문을 추가한다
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
```
