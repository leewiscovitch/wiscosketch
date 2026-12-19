#!/usr/bin/env python3
"""The spike's stand-in for sketchd: serves page/, an event stream, /emit, /log and /app/.

  python3 standin.py <port> [--app DIR]     # DIR holds the updater's files and latest.json (default ./app)

GET /events      server-sent events: `tick` every 20 s, `open` when /emit is called
GET /emit?now=1&ontop=1&name=test   sends `open` {name, now, ontop} to every listener
POST /log        one line from the page, appended to standin-<port>.log beside this file
GET /app/<file>  the updater's files ({{origin}} in a .json file: the address the client used)
"""
import http.server, json, os, queue, socketserver, sys, threading, time, urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8765
APP = sys.argv[sys.argv.index("--app") + 1] if "--app" in sys.argv else os.path.join(HERE, "app")
LOG = os.path.join(HERE, f"standin-{PORT}.log")
listeners, lock = [], threading.Lock()

def send(event, data):
    with lock:
        for q in listeners:
            q.put((event, data))

def ticker():
    while True:
        time.sleep(20)
        send("tick", {"t": time.time()})

class H(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **k):
        super().__init__(*a, directory=os.path.join(HERE, "page"), **k)

    def log_message(self, fmt, *args):
        pass

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        if u.path == "/events":
            return self.events()
        if u.path == "/emit":
            q = urllib.parse.parse_qs(u.query)
            d = {"name": q.get("name", ["test"])[0], "now": q.get("now", ["0"])[0] == "1", "ontop": q.get("ontop", ["0"])[0] == "1"}
            send("open", d)
            with lock:
                n = len(listeners)
            return self.reply(200, json.dumps({"sent": d, "listeners": n}))
        if u.path.startswith("/app/"):
            f = os.path.join(APP, os.path.basename(u.path))
            if not os.path.isfile(f):
                return self.reply(404, "not here")
            with open(f, "rb") as fh:
                body = fh.read()
            if f.endswith(".json"):
                # {{origin}} in latest.json becomes the address this client used, so one file serves every laptop
                body = body.replace(b"{{origin}}", ("http://" + self.headers.get("Host", "")).encode())
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Content-Type", "application/json" if f.endswith(".json") else "application/octet-stream")
            self.end_headers()
            self.wfile.write(body)
            return
        return super().do_GET()

    def do_POST(self):
        if self.path == "/log":
            n = int(self.headers.get("Content-Length", 0))
            line = self.rfile.read(min(n, 4000)).decode("utf-8", "replace").replace("\n", " ")
            with lock, open(LOG, "a") as fh:
                fh.write(f"{time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())} {self.client_address[0]} {line}\n")
            return self.reply(204, "")
        return self.reply(404, "no")

    def reply(self, code, text):
        body = text.encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def events(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Cache-Control", "no-cache")
        self.end_headers()
        q = queue.Queue()
        with lock:
            listeners.append(q)
        try:
            self.wfile.write(b": hello\n\n"); self.wfile.flush()
            while True:
                try:
                    ev, data = q.get(timeout=20)
                    self.wfile.write(f"event: {ev}\ndata: {json.dumps(data)}\n\n".encode())
                except queue.Empty:
                    self.wfile.write(b": keep\n\n")
                self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            pass
        finally:
            with lock:
                listeners.remove(q)

class S(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True

if __name__ == "__main__":
    threading.Thread(target=ticker, daemon=True).start()
    print(f"stand-in on port {PORT}, log {LOG}", flush=True)
    S(("", PORT), H).serve_forever()
