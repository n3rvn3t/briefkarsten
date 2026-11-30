"""Test-SMTP-Server: STARTTLS auf 587 (Pflicht vor AUTH), implizites TLS auf 465.
Zugelassen: tobi@example.org / geheim123. Jede Nachricht landet als Datei in
/opt/testmail/outbox und zusätzlich im Maildir von tobi (für den Rundlauf)."""
import asyncio, ssl, os, time, json, sys
from aiosmtpd.controller import Controller
from aiosmtpd.smtp import AuthResult, LoginPassword

OUT = "/opt/testmail/outbox"; MAILDIR = "/opt/testmail/mail/tobi/Maildir/new"
os.makedirs(OUT, exist_ok=True)

def auth(server, session, envelope, mechanism, data):
    ok = isinstance(data, LoginPassword) and data.login == b"tobi@example.org" and data.password == b"geheim123"
    return AuthResult(success=ok, handled=False)

class Handler:
    async def auth_XOAUTH2(self, server, args):
        # args = ["AUTH", "XOAUTH2", <base64>] (Initial Response) oder Rückfrage.
        import base64
        blob = args[1] if len(args) > 1 else (await server.challenge_auth("", encode_to_b64=False)).decode()
        raw = base64.b64decode(blob).decode(errors="replace")
        ok = raw == "user=tobi@example.org\x01auth=Bearer GOOD-TOKEN\x01\x01"
        return AuthResult(success=ok, handled=False)

    async def handle_DATA(self, server, session, envelope):
        name = f"{time.time():.6f}"
        with open(f"{OUT}/{name}.json", "w") as f:
            json.dump({"from": envelope.mail_from, "rcpt": envelope.rcpt_tos, "tls": session.ssl is not None}, f)
        with open(f"{OUT}/{name}.eml", "wb") as f:
            f.write(envelope.original_content)
        if "tobi@example.org" in envelope.rcpt_tos:
            path = f"{MAILDIR}/{name}.smtp"
            with open(path, "wb") as f:
                f.write(envelope.original_content)
            os.chown(path, int(sys.argv[1]), int(sys.argv[2]))
        return "250 OK"

ctx = ssl.create_default_context(ssl.Purpose.CLIENT_AUTH)
ctx.load_cert_chain("/opt/testmail/server.crt", "/opt/testmail/server.key")
starttls = Controller(Handler(), hostname="127.0.0.1", port=587, tls_context=ctx, require_starttls=True,
                      authenticator=auth, auth_require_tls=True, server_hostname="localhost")
implicit = Controller(Handler(), hostname="127.0.0.1", port=465, ssl_context=ctx,
                      authenticator=auth, auth_require_tls=False, server_hostname="localhost")
starttls.start(); implicit.start()
print("smtp läuft", flush=True)
asyncio.get_event_loop().run_forever()
