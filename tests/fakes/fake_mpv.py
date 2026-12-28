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
if url.startswith("started with "):
    sys.exit(0 if url.removeprefix("started with ") in sys.argv else 1)
if url.startswith("expects "):
    command = url.removeprefix("expects ").encode()
    with Listener(pipe, family="AF_PIPE") as listener, listener.accept() as connection:
        sys.exit(0 if command in connection.recv_bytes() else 1)
if url == "silent":
    with Listener(pipe, family="AF_PIPE") as listener, listener.accept() as connection:
        connection.recv_bytes()
        time.sleep(30)
if url.startswith("answers "):
    answer = url.removeprefix("answers ")
    with Listener(pipe, family="AF_PIPE") as listener, listener.accept() as connection:
        connection.recv_bytes()
        connection.send_bytes(b'{"event":"playback-restart"}\n')
        connection.send_bytes(f'{{"data":{answer},"request_id":1,"error":"success"}}\n'.encode())
        time.sleep(30)
time.sleep(30)
