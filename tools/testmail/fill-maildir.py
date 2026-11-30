"""Füllt ein Maildir mit 40 Testnachrichten. Aufruf: python3 fill-maildir.py <pfad/zum/Maildir>"""
import os, sys, time, email.utils
from email.message import EmailMessage
base = sys.argv[1] if len(sys.argv) > 1 else "Maildir"
for d in ("new","cur","tmp"): os.makedirs(f"{base}/{d}", exist_ok=True)
senders = [("GitHub","noreply@github.com"),("Anna Müller","anna.mueller@gmail.com"),("DHL Paket","noreply@dhl.de"),
 ("Hetzner Online","rechnung@hetzner.com"),(None,"max.mustermann@web.de"),("Microsoft","account-security-noreply@accountprotection.microsoft.com"),
 ("Wikipedia","newsletter@wikimedia.org"),("Deutsche Bahn","buchungsbestaetigung@bahn.de")]
now = time.time()
for i in range(40):
    name, addr = senders[i % len(senders)]
    m = EmailMessage()
    m["From"] = email.utils.formataddr((name, addr)) if name else addr
    m["To"] = "Tobi <tobi@example.org>"
    m["Subject"] = f"Testnachricht {i+1}: Grüße aus {addr.split('@')[1]}"
    ts = now - i * 3600 * 7
    m["Date"] = email.utils.formatdate(ts, localtime=True)
    m["Message-ID"] = email.utils.make_msgid(domain="example.org")
    text = f"Hallo Tobi,\n\ndas ist Nachricht Nummer {i+1} mit Umlauten: äöü ß.\n\nViele Grüße\n{name or addr}"
    m.set_content(text)
    if i % 3 == 0:
        m.add_alternative(f"<html><body><p>Hallo <b>Tobi</b>,</p><p>HTML-Nachricht {i+1}</p><img src='https://example.com/track.png'></body></html>", subtype="html")
    if i % 5 == 0:
        m.add_attachment(b"%PDF-1.4 test", maintype="application", subtype="pdf", filename=f"rechnung-{i}.pdf")
    flags = "S" if i > 4 else ""
    if i == 2: flags += "F"
    fn = f"{int(ts)}.M{i}P1.test:2,{''.join(sorted(flags))}"
    with open(f"{base}/cur/{fn}", "wb") as f: f.write(bytes(m))
    os.utime(f"{base}/cur/{fn}", (ts, ts))
print("ok")
