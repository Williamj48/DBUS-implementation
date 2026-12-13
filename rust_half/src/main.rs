// use final_project::Message;
// use std::net::UdpSocket;
// 
// fn main() {
//     let mut buf = [0; 4096];
// 
//     let sock = UdpSocket::bind("127.0.0.1:54321").unwrap();
//     sock.connect("127.0.0.1:54322").unwrap();
// 
//     println!("Connected...");
// 
//     loop {
//         println!("Waiting for data...");
//         let _len = sock.recv(&mut buf).unwrap();
//         // let msg = Message::deserialize(buf);
//         // sock.send(msg.serialize());
//         sock.send(&buf[.._len]).unwrap();
//         println!("Sending data...");
//     }
// }

// use std::os::unix::net::UnixDatagram;

// fn main() {
//     let mut buf = [0; 4096];
// 
//     let server_path = "/tmp/dbus_server.sock";
//     let client_path = "/tmp/dbus_client.sock";
// 
//     let _ = std::fs::remove_file(server_path);
// 
//     let sock = UnixDatagram::bind(server_path).unwrap();
//     sock.connect(client_path).unwrap();
// 
//     println!("Connected...");
// 
//     loop {
//         println!("Waiting for data...");
//         let len = sock.recv(&mut buf).unwrap();
//         sock.send(&buf[..len]).unwrap();
//         println!("Sending data...");
//     }
// }

use std::net::UdpSocket;
use std::os::unix::net::UnixDatagram;
use std::thread;

fn run_udp_daemon() {
    let mut buf = [0; 4096];
    let sock = UdpSocket::bind("127.0.0.1:54321").unwrap();
    sock.connect("127.0.0.1:54322").unwrap();
    println!("[udp] Connected...");
    loop {
        let len = sock.recv(&mut buf).unwrap();
        sock.send(&buf[..len]).unwrap();
        println!("[udp] Echoed {len} bytes");
    }
}

fn run_unix_daemon() {
    let mut buf = [0; 4096];
    let server_path = "/tmp/dbus_server.sock";
    let _ = std::fs::remove_file(server_path);
    let sock = UnixDatagram::bind(server_path).unwrap();
    println!("[unix] Connected...");
    loop {
        let (len, addr) = sock.recv_from(&mut buf).unwrap();
        sock.send_to(&buf[..len], addr.as_pathname().unwrap()).unwrap();
        println!("[unix] Echoed {len} bytes");
    }
}

fn main() {
    let udp_thread = thread::spawn(run_udp_daemon);
    let unix_thread = thread::spawn(run_unix_daemon);

    udp_thread.join().unwrap();
    unix_thread.join().unwrap();
}
