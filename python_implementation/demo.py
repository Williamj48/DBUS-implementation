import multiprocessing
import os
import signal
import subprocess
from final_project import (
    DBusConnection,
    DBusUnixConnection,
    DBusFdListener,
    DBusFdConnection,
    Message,
    DBusType,
)


def kill_stale_demo_processes():
    """Kill a leftover process so all of the runs are clean"""

    try:
        output = subprocess.check_output(["pgrep", "-f", "demo.py"], text=True)
    except subprocess.CalledProcessError:
        return  # no matches, nothing to clean up

    my_pid = os.getpid()
    for line in output.splitlines():
        pid = int(line.strip())
        if pid == my_pid:
            continue
        try:
            os.kill(pid, signal.SIGKILL)
            print(f"[cleanup] killed stale process {pid}")
        except ProcessLookupError:
            pass  # already gone


def test_udp(udp_conn):
    msg = Message("daemon", "me", [DBusType.String], b"hello over udp")
    udp_conn.send(msg)
    # reply = udp_conn.receive()
    # print("UDP Socket check worked:", type(reply))
    udp_conn.receive()
    print("UDP Socket check worked:")


def test_unix(unix_conn):
    msg = Message("daemon", "me", [DBusType.String], b"hello over unix")
    unix_conn.send(msg)
    unix_conn.receive()
    # reply = unix_conn.receive()
    # print("UNIX socket check worked:", type(reply))
    print("UNIX socket check worked:")


def fd_receiver(ready):

    """
    This process binds the listening socket and waits for the sender
    """

    # Never opens a file and only receives what is written
    # on the fd
    print("[receiver] binding and waiting for a connection")
    listener = DBusFdListener.bind()
    ready.set()
    conn = listener.accept()
    print("[receiver] sender connected, waiting to receive the fd")

    # Ge thet fd and print the data that is received
    data, fd = conn.receive_fd()
    # print(f"[receiver] got fd {fd} and message {data} from the sender")

    f = os.fdopen(fd, "r")
    contents = f.read()
    print(f"[receiver] reading through the received fd: {contents}")


def fd_sender(ready, text):
    ready.wait()

    with open("/tmp/fd_demo.txt", "w") as f:
        f.write(text)

    # Make a file to put the fd so that are able to see
    shared = open("/tmp/fd_demo.txt", "r")
    print(f"[sender] opened /tmp/fd_demo.txt for reading as fd {shared.fileno()}")

    conn = DBusFdConnection.connect()
    print("[sender] connected to the receiver, sending the fd")
    conn.send_fd(text.encode(), shared.fileno())
    print("[sender] fd sent. receiver can now read the file through the fd.")


def test_fd_passing():
    """ 
    Ask for input here to pass to the child program, if you
    ask inside the child program you will hit EOF Error.
    """


    text = input("[sender] type the message to send to the other process: ")

    ctx = multiprocessing.get_context("fork")
    ready = ctx.Event()
    p_recv = ctx.Process(target=fd_receiver, args=(ready,))
    p_send = ctx.Process(target=fd_sender, args=(ready, text))
    p_recv.start()
    p_send.start()
    p_recv.join()
    p_send.join()


if __name__ == "__main__":
    kill_stale_demo_processes()

    unix_conn = DBusUnixConnection.open_dbus_connection()
    udp_conn = DBusConnection.open_dbus_connection()

    input("""Connections opened. 
Now start the daemon bash: `cargo run` 
Press Enter to continue the execution of the program""")

    test_udp(udp_conn)
    test_unix(unix_conn)
    test_fd_passing()
