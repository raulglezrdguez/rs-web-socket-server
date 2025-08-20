use std::net::TcpListener;
use std::io::{Read, Write};

fn main() {
    let host = String::from("127.0.0.1");
    let port = 8888;
    let connection_string = host + ":" + &port.to_string();
    let connection = TcpListener::bind(connection_string).unwrap();
    println!("Running on port: {port}");

    for stream in connection.incoming() {
        let mut stream = stream.unwrap();
        println!("Connection stablished");
        let mut buffer = [0; 1024];
        stream.read(&mut buffer).unwrap();
        let s = buffer.split(|num| *num == 0).next().unwrap();
        println!("Received: {:?}", str::from_utf8(&s).unwrap());
        stream.write(&mut buffer).unwrap();
    }

}
