#!/usr/bin/env python3
# noqa: EXE001
"""Backend that counts connections and requests, stats: GET /stats."""

import argparse
import json
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

lock = threading.Lock()
connections = 0
requests = 0

class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"  # keep-alive!! otherwise wrk gets a new connection per request
    disable_nagle_algorithm = True

    def setup(self):
        global connections
        super().setup()
        with lock:
            connections += 1

    def do_GET(self):
        global requests
        if self.path == "/stats":
            with lock:
                # -1: the connection that is asking for stats is counted too
                body = json.dumps({"port": args.port, "connections": connections - 1,
                                   "requests": requests}).encode()
        else:
            with lock:
                requests += 1
            if args.delay_ms:
                time.sleep(args.delay_ms / 1000)
            body = b"ok\n"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *a):  # pyright: ignore[reportIncompatibleMethodOverride]
        pass

p = argparse.ArgumentParser()
p.add_argument("--port", type=int, required=True)
p.add_argument("--delay-ms", type=int, default=0)
args = p.parse_args()
ThreadingHTTPServer(("127.0.0.1", args.port), Handler).serve_forever()
