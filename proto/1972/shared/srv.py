"""PROTOTYPE (#1925): a server with a counter. argv: port, or 0. It prints its URL, and logs its start and its end to $LOG.
/get reads, /inc and /dec change, /late?MS changes after MS, /die?MS ends the server after MS."""
import http.server, os, signal, sys, threading, time

LOG = os.environ["LOG"]
def log(*words):
    with open(LOG, "a") as file:
        print(*words, os.getpid(), file=file)

count = 0
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        global count
        path, _, ms = self.path.partition("?")
        def add():
            global count
            count += 1
        after = float(ms or 0) / 1000
        if path == "/inc": count += 1
        if path == "/dec": count -= 1
        if path == "/late": threading.Timer(after, add).start()
        if path == "/die": threading.Timer(after, lambda: os._exit(3)).start()
        body = str(count).encode()
        self.send_response(200); self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def log_message(self, form, *args):
        print("srv:", self.path, file=sys.stderr, flush=True)

class Server(http.server.ThreadingHTTPServer):
    allow_reuse_address = "NOREUSE" not in os.environ
    allow_reuse_port = False

def ends(signum, _):
    log("end", signal.Signals(signum).name)
    os._exit(0)

if __name__ == "__main__":
    signal.signal(signal.SIGTERM, ends)
    signal.signal(signal.SIGINT, ends)
    server = Server(("127.0.0.1", int(sys.argv[1])), Handler)
    log("start")
    print(f"http://127.0.0.1:{server.server_port}", flush=True)
    server.serve_forever()
