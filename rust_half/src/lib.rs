use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::os::fd::RawFd;
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use sendfd::{RecvWithFd, SendWithFd};

const FD_SOCKET_PATH: &str = "/tmp/dbus_fd.sock";
type Bytes = Vec<u8>;

#[pyclass]
struct DBusConnection {
    sock: UdpSocket,
    buf: [u8; 4096],
}

#[pyclass]
struct DBusUnixConnection {
    sock: UnixDatagram,
    buf: [u8; 4096],
}


#[pymethods]
impl DBusConnection {
    #[staticmethod]
    fn open_dbus_connection() -> Self {
        let sock = UdpSocket::bind("127.0.0.1:54322").unwrap();
        sock.connect("127.0.0.1:54321").unwrap();
        Self {
            sock,
            buf: [0; 4096],
        }
    }

    fn send(&self, message: PyRef<'_, Message>) {
        self.sock
            .send(
                &bincode_next::serde::encode_to_vec(
                    message.clone(),
                    bincode_next::config::standard(),
                )
                .unwrap(),
            )
            .unwrap();
    }

    fn receive(&mut self) -> Message {
        self.sock.recv(&mut self.buf).unwrap();
        bincode_next::serde::decode_from_slice(&self.buf, bincode_next::config::standard())
            .unwrap()
            .0
    }
}

#[pymethods]
impl DBusUnixConnection {
    #[staticmethod]
    fn open_dbus_connection() -> Self {
        let client_path = "/tmp/dbus_client.sock";

        let _ = std::fs::remove_file(client_path);

        let sock = UnixDatagram::bind(client_path).unwrap();
        Self {
            sock,
            buf: [0; 4096],
        }
    }

    fn send(&self, message: PyRef<'_, Message>) {
        self.sock
            .send_to(
                &bincode_next::serde::encode_to_vec(
                    message.clone(),
                    bincode_next::config::standard(),
                )
                .unwrap(),
                "/tmp/dbus_server.sock",
            )
            .unwrap();
    }

    fn receive(&mut self) -> Message {
        let (len, _addr) = self.sock.recv_from(&mut self.buf).unwrap();
        bincode_next::serde::decode_from_slice(&self.buf[..len],
bincode_next::config::standard())
            .unwrap()
            .0
    }
}


#[pyclass]
struct DBusFdListener {
    listener: UnixListener,
}

#[pymethods]
impl DBusFdListener {
    #[staticmethod]
    fn bind() -> Self {
        let _ = std::fs::remove_file(FD_SOCKET_PATH);
        let listener = UnixListener::bind(FD_SOCKET_PATH).unwrap();
        Self { listener }
    }

    fn accept(&self) -> DBusFdConnection {
        let (stream, _addr) = self.listener.accept().unwrap();
        DBusFdConnection {
            stream,
            buf: [0; 4096],
        }
    }
}

#[pyclass]
struct DBusFdConnection {
    stream: UnixStream,
    buf: [u8; 4096],
}

#[pymethods]
impl DBusFdConnection {
    #[staticmethod]
    fn connect() -> Self {
        let stream = UnixStream::connect(FD_SOCKET_PATH).unwrap();
        Self {
            stream,
            buf: [0; 4096],
        }
    }

    fn send_fd(&self, data: Bytes, fd: RawFd) {
        self.stream.send_with_fd(&data, &[fd]).unwrap();
    }

    fn receive_fd(&mut self) -> (Bytes, RawFd) {
        let mut fds = [0 as RawFd; 1];
        let (n, _nfds) = self.stream.recv_with_fd(&mut self.buf, &mut fds).unwrap();
        (self.buf[..n].to_vec(), fds[0])
    }
}

#[pyclass]
#[derive(Serialize, Deserialize, Clone)]
struct Message {
    header: Header,
    body: Bytes,
}

#[pymethods]
impl Message {
    #[new]
    fn create_message(
        destination: String,
        sender: String,
        signature: Vec<PyRef<'_, DBusType>>,
        body: Bytes,
    ) -> Self {
        Self {
            header: Header {
                body_length: body.len(),
                fields: Fields {
                    destination,
                    sender,
                    signature: signature.iter().map(|x| **x).collect(),
                },
            },

            body,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct Header {
    body_length: usize,
    fields: Fields,
}

#[derive(Serialize, Deserialize, Clone)]
struct Fields {
    destination: String,
    sender: String,
    signature: Vec<DBusType>,
}

#[pyclass]
#[derive(Serialize, Deserialize, Clone, Copy)]
enum DBusType {
    Int,
    Bool,
    Double,
    String,
    Array,
    Struct,
}

#[pymodule]
fn final_project(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<DBusConnection>()?;
    m.add_class::<DBusUnixConnection>()?;   // new
    m.add_class::<DBusFdListener>()?;
    m.add_class::<DBusFdConnection>()?;
    m.add_class::<Message>()?;
    m.add_class::<DBusType>()?;
    Ok(())
}
