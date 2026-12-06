import socket, ssl, sys, threading
# Aufruf: smtp-attrappe.py <zertifikat.pem> <schlüssel.pem>; nimmt auf Port 465 jede Anmeldung an.
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(sys.argv[1], sys.argv[2])
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(("127.0.0.1", 465)); s.listen(5)
def h(c):
    try:
        c = ctx.wrap_socket(c, server_side=True); f = c.makefile("rb")
        c.sendall(b"220 mail.test ESMTP\r\n")
        for line in f:
            l = line.decode().strip().upper()
            if l.startswith(("EHLO","HELO")): c.sendall(b"250-mail.test\r\n250 AUTH PLAIN LOGIN\r\n")
            elif l.startswith("AUTH"): c.sendall(b"235 ok\r\n")
            elif l.startswith("QUIT"): c.sendall(b"221 bye\r\n"); break
            else: c.sendall(b"250 ok\r\n")
    except Exception: pass
while True:
    c, _ = s.accept(); threading.Thread(target=h, args=(c,), daemon=True).start()
