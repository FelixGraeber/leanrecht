# DIP-Watch auf dem Hetzner-VPS

Prüft täglich die 20 neuesten Gesetzentwürfe des Bundestages (DIP-API, `drucksache-text`)
mit `hdr.rs` und `ci-lint` gegen alle Bundesgesetze. Ergebnis:
`/var/lib/leanrecht/results/dip_ci_live.json`, Rohdaten und HdR-Fixtures unter
`/var/lib/leanrecht/dip/`. Der Dienst sendet nichts nach außen außer den Abrufen bei DIP und
gesetze-im-internet.de.

## Einrichtung (einmalig, als root)

```sh
useradd --system --home /var/lib/leanrecht --shell /usr/sbin/nologin leanrecht
install -d -o root -g root /opt/leanrecht/bin /etc/leanrecht
cargo build --release   # im Repository, Rust 1.88+
install -m 0755 target/release/leanrecht /opt/leanrecht/bin/leanrecht
# optional: eigener DIP-Schlüssel, sonst gilt der öffentliche
install -m 0600 /dev/null /etc/leanrecht/dip-watch.env   # Inhalt: DIP_API_KEY=…
install -m 0644 deploy/hetzner-vps/leanrecht-dip-watch.{service,timer} /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now leanrecht-dip-watch.timer
```

Der erste Lauf lädt den GII-Korpus (rund 290 MB), danach nur fehlende Dateien. Für eine
wöchentliche Vollaktualisierung genügt ein zweiter Timer oder Cron-Eintrag mit
`leanrecht fetch --data-dir /var/lib/leanrecht/gii --force`.

## Betrieb

```sh
systemctl start leanrecht-dip-watch.service      # sofort ausführen
journalctl -u leanrecht-dip-watch.service -n 50  # Protokoll
systemctl list-timers leanrecht-dip-watch.timer  # nächster Lauf
```

Exit-Code ungleich 0 bedeutet Abruf- oder Prüffehler, nicht „Entwurf fehlerhaft“; das steht
je Entwurf im Feld `status` (`--streng` würde neue Fehler als Exit-Code 1 melden).
