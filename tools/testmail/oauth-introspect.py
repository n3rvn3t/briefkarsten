"""Nachgebauter OAuth-Introspection-Endpunkt für Dovecot: Token GOOD-TOKEN gehört tobi@example.org."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json, urllib.parse
class H(BaseHTTPRequestHandler):
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0))).decode()
        token = urllib.parse.parse_qs(body).get("token", [""])[0]
        ok = token == "GOOD-TOKEN"
        data = json.dumps({"active": ok, "email": "tobi@example.org"} if ok else {"active": False}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data))); self.end_headers(); self.wfile.write(data)
    def log_message(self, *a): pass
HTTPServer(("127.0.0.1", 8099), H).serve_forever()
