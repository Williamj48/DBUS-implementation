# DBUS Implementation

# Building and Running There are 2 parts: the library and
the daemon.
- The daemon isn't much of a daemon right now, but you can
  start it with `cargo run` in the project's top level
directory. I included my target/ so mayyybe you can just run
the binary, but you might have to rebuild it anyway. But
that shouldn't be too hard; cargo is nice.
- The python bindings part takes more setup and might be a
  hassle. First, get a python venv working and sourced and
install maturin. Then run `cargo build` and `maturin
develop`. I included my .venv in the commit so you shouldn't
actually have to worry about building it. Unless maybe
that's broken.

# Python Demo
The demo has the user verify the Rust implmentation of the
DBUS is started. It then does a handshake over both the UDP
and the UNIX socket.

The user will be asked for a message to send. Two processes
will be started, a sender and a receiver. The message will
be passed to the sender through an argument and it will
write to the fd that is given to it by the OS. The
receiver will read the text through the fd it is passed
through the DBUS implementation and display the text. 


# Links
https://www.freedesktop.org/wiki/IntroductionToDBus/?__goaway_challenge=meta-refresh&__goaway_id=7323cdb34b7cbd38789de191da13030a&__goaway_referer=https%3A%2F%2Fwww.google.com%2F

## Good Overview
https://wiki.archlinux.org/title/D-Bus

## A Lot of Detail
https://freedesktop.org/wiki/Software/dbus/?__goaway_challenge=meta-refresh&__goaway_id=49bbbc16a70a44eb8d3a2c9ab29598b7&__goaway_referer=https%3A%2F%2Fwiki.archlinux.org%2Ftitle%2FD-Bus

## Python API
https://jeepney.readthedocs.io/en/latest/api/core.html
