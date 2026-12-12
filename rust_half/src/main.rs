// use final_project::Message;
use std::net::UdpSocket;

fn main() {
    let mut buf = [0; 4096];

    let sock = UdpSocket::bind("127.0.0.1:54321").unwrap();
    sock.connect("127.0.0.1:54322").unwrap();

    println!("Connected...");

    loop {
        println!("Waiting for data...");
        let _len = sock.recv(&mut buf);
        // let msg = Message::deserialize(buf);
        // sock.send(msg.serialize());
        sock.send(&buf).unwrap();
        println!("Sending data...");
    }
}
