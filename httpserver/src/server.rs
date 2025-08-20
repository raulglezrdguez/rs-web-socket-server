use std::io::prelude::*;
use std::net::TcpListener;
use std::str;

use super::router::Router;
use http::httprequest::HttpRequest;

pub struct Server<'a> {
    socket_addr: &'a str,
}

impl<'a> Server<'a> {
    pub fn new(socket_addr: &'a str) -> Self {
        Server { socket_addr }
    }

    pub fn run(&self) {
        let connection = TcpListener::bind(self.socket_addr).unwrap();
        println!("running at: {}", self.socket_addr);

        for stream in connection.incoming() {
            let mut stream = stream.unwrap();
            let mut buffer = [0; 250];
            stream.read(&mut buffer).unwrap();

            let req: HttpRequest = String::from_utf8(buffer.to_vec()).unwrap().into();
            Router::route(req, &mut stream);
        }
    }
}