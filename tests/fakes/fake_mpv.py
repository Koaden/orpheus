"""Stands for mpv: the URL it is given says how it behaves."""

import sys
import time
from multiprocessing.connection import Listener

PIPE_OPTION = "--input-ipc-server="

url = sys.argv[-1]
pipe = next(arg.removeprefix(PIPE_OPTION) for arg in sys.argv if arg.startswith(PIPE_OPTION))

if url == "ends":
    sys.exit(0)
if url == "refused":
    sys.exit(2)
if url == "waits-for-pause":
    with Listener(pipe, family="AF_PIPE") as listener, listener.accept() as connection:
        sys.exit(0 if b"pause" in connection.recv_bytes() else 1)
time.sleep(30)
