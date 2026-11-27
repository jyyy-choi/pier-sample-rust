//! 의존성 없이 표준 라이브러리만 쓰는 작은 HTTP 서버 (샘플이라 빌드가 빠르도록).
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = TcpListener::bind(format!("0.0.0.0:{port}"))?;
    println!("listening on {port}");
    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                if let Err(e) = handle(s) {
                    eprintln!("connection error: {e}");
                }
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream) -> std::io::Result<()> {
    let mut first = String::new();
    BufReader::new(&stream).read_line(&mut first)?;
    let path = first.split_whitespace().nth(1).unwrap_or("/").to_owned();
    let (ctype, body) = if path.starts_with("/healthz") {
        ("application/json", "{\"ok\":true}".to_owned())
    } else {
        (
            "text/html; charset=utf-8",
            format!(
                "<!doctype html><meta charset=\"utf-8\"><title>pier sample · rust</title>\
<main style=\"font-family:system-ui;margin:3rem auto;max-width:34rem;line-height:1.7\">\
<h1>pier sample · Rust</h1><p>cargo build --release 결과를 debian slim 에서 실행합니다.</p>\
<p>요청 경로: {path}</p><p><a href=\"/healthz\">/healthz</a></p></main>"
            ),
        )
    };
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
