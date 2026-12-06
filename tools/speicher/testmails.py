# Aufruf: testmails.py <Mails im Posteingang> <Mails im Archiv> <Maildir>
import os, random, time, email.utils, sys
random.seed(1)
base = sys.argv[3]  # Maildir des Testnutzers
def mk(folder, n, start):
    d = base if folder == "INBOX" else f"{base}/.{folder}"
    for s in ("cur","new","tmp"): os.makedirs(f"{d}/{s}", exist_ok=True)
    domains = ["amazon.de","paypal.de","github.com","heise.de","dhl.de","spiegel.de","ebay.de","web.de","gmx.net","sparkasse.de","bahn.de","zalando.de","otto.de","ikea.com","netflix.com","spotify.com","google.com","microsoft.com","apple.com","mozilla.org"] + [f"firma{i}.de" for i in range(200)]
    for i in range(n):
        dom = random.choice(domains)
        t = start - i*1800
        html = "<html><body style='font-family:Arial'>" + "".join(f"<p>Absatz {k}: Lorem ipsum dolor sit amet, consectetur adipiscing elit. <a href='https://{dom}/x{k}'>Link</a></p>" for k in range(random.randint(5,40))) + "<table width=600>" + "<tr><td style='background:#eee'>Zelle</td></tr>"*20 + "</table></body></html>"
        msg = f"""From: Absender {i} <info@{dom}>
To: tobi@mail.test
Subject: Testmail {i} von {dom}
Date: {email.utils.formatdate(t, localtime=False)}
Message-ID: <{folder}.{i}@{dom}>
MIME-Version: 1.0
Content-Type: multipart/alternative; boundary="b{i}"

--b{i}
Content-Type: text/plain; charset=utf-8

Hallo, das ist Testmail {i}.
--b{i}
Content-Type: text/html; charset=utf-8

{html}
--b{i}--
"""
        fn = f"{d}/cur/{t}.{folder}{i}.host:2,{'S' if i>30 else ''}"
        open(fn,"w").write(msg); os.utime(fn,(t,t))
now = int(time.time())
mk("INBOX", int(sys.argv[1]), now)
mk("Archiv", int(sys.argv[2]), now - 86400*30)
mk("Sent", 500, now)
