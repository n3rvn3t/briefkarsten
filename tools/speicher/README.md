# Speicher messen

Misst den Arbeitsspeicher (PSS und RSS) von Briefkarsten unter Linux samt
WebKit-Prozessen, mit einem Testkonto auf einem lokalen Dovecot. So lassen sich
Änderungen vorher und nachher vergleichen.

## Aufbau (einmalig, Ubuntu/Debian)

```sh
sudo apt install dovecot-imapd xvfb dbus-x11 gnome-keyring webkit2gtk-driver
cargo install tauri-driver
```

1. Eigene Test-CA und ein Serverzertifikat für `mail.test` erzeugen, die CA ins
   System übernehmen (`/usr/local/share/ca-certificates`, `update-ca-certificates`)
   und `127.0.0.1 mail.test` in `/etc/hosts` eintragen.
2. Dovecot: nur IMAPS, `passdb` als passwd-file mit
   `test@mail.test:{PLAIN}geheim`, `mail_location = maildir:~/Maildir`.
3. Testmails erzeugen, z. B. 5000 im Posteingang und 5000 im Archiv:
   `python3 testmails.py 5000 5000 /var/vmail/test@mail.test/Maildir`
4. SMTP-Attrappe für die Kontoprüfung: `python3 smtp-attrappe.py srv.crt srv.key`

## Messen

```sh
npm --prefix ui run build
cargo build --release -p briefkarsten --features tauri/custom-protocol
./messen.sh target/release/briefkarsten setup /tmp/setup.json /tmp/bk-home   # Konto anlegen, abgleichen
cp -a /tmp/bk-home /tmp/bk-seed                                               # Stand sichern
./messen.sh target/release/briefkarsten run /tmp/ergebnis.json /tmp/bk-run    # Szenarien messen (Kopie von bk-seed)
```

Gemessen wird: Start, 20 Mails öffnen, Posteingang und Archiv ganz durchscrollen,
zurück in den Posteingang und zuletzt Fenster in den Infobereich schließen.
Unter Xvfb gibt es keine Grafikkarte; WebKit zeichnet beschleunigt dann mit
llvmpipe, was die Werte mit Hardwarebeschleunigung höher ausfallen lässt als auf
einem Rechner mit GPU.
