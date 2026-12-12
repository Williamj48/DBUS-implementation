use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use std::net::UdpSocket;

type Bytes = Vec<u8>;

#[pyclass]
struct DBusConnection {
    sock: UdpSocket,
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
    m.add_class::<Message>()?;
    m.add_class::<DBusType>()?;
    Ok(())
}
