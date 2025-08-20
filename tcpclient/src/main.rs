use std::net::TcpStream;
use std::io::{Read, Write};

fn main() {
    let host = String::from("localhost");
    let port = 8888;
    let connection_string = host + ":" + &port.to_string();

    let mut stream = TcpStream::connect(connection_string).unwrap();
    let hello = String::from("Hello");
    stream.write(hello.as_bytes()).unwrap();
    let mut response = [0; 5];
    stream.read(&mut response).unwrap();
    println!("Received from server: {:?}", str::from_utf8(&response).unwrap());
}
