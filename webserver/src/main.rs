use std::net::{TcpListener, TcpStream};
use std::io::BufReader;
use std::io::prelude::*;
use std::{fs, result};
fn main() {
    let listener = TcpListener::bind("127.0.0.1:6741").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        read_connection(stream);
    }
}

fn read_connection(mut stream: TcpStream){
    let buffer_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buffer_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let status_line = "HTTP/1.1 200 OK";
    let content = fs::read_to_string("htdocs/index.html").unwrap();
    let length = content.len();

    let respone = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{content}"); 
    stream.write_all(respone.as_bytes()).unwrap();
}
