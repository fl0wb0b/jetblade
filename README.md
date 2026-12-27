# Jetblade

Ein schnelles Zukunfts-Rennspiel für Mac und Windows: 30 Gleiter, 12 Strecken in 7 Welten, Cups, Zeitfahren, Abräumer-Modus und Duell zu zweit an einem Bildschirm.

![Titelbild von Jetblade](docs/titel.jpg)

| | |
|---|---|
| ![Weite See](docs/weite-see.jpg) Weite See | ![Lagunenring](docs/lagunenring.jpg) Lagunenring |
| ![Zunderschleife](docs/zunderschleife.jpg) Zunderschleife | ![Dockfieber](docs/dockfieber.jpg) Dockfieber |
| ![Nadelöhr](docs/nadeloehr.jpg) Nadelöhr | ![Duell zu zweit](docs/duell.jpg) Duell zu zweit |

## Starten

**Herunterladen:** [Windows](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-windows.zip) | [Mac](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-mac.zip) | [alle Versionen](https://github.com/fl0wb0b/jetblade/releases)

**Mac** (ab macOS 11, Apple und Intel)
1. `Jetblade-mac.zip` öffnen.
2. `Jetblade.app` doppelklicken. Beim ersten Mal blockiert macOS das Spiel, weil es nicht bei Apple angemeldet ist.
3. In den Systemeinstellungen unter „Datenschutz & Sicherheit“ ganz unten „Dennoch öffnen“ anklicken.

**Windows** (10 oder 11, 64 Bit, Grafikkarte mit OpenGL 3.3)
1. `Jetblade-windows.zip` entpacken.
2. `Jetblade.exe` doppelklicken. Zeigt Windows eine Warnung: „Weitere Informationen“, dann „Trotzdem ausführen“.

## Steuerung

| | Tastatur | Gamepad |
|---|---|---|
| Gas, Bremse | Pfeil hoch, runter oder W, S | A, X oder RT, LT |
| Lenken | Pfeile oder A, D | Linker Stick |
| Boost (ab Runde 2) | Leertaste | B |
| Luftbremse | Q, E | LB, RB |
| Rammen | Q oder E doppelt | LB oder RB doppelt |
| Drehangriff | F | Y |
| Nase im Flug | Runter hebt, Umschalt senkt | Linker Stick |

Die Tasten für Spieler 2 stehen im Spiel unter „Steuerung“.

## Selbst bauen

[Rust](https://rustup.rs) installieren, dann `cargo run --release`. Die Mac-App baut `paket/mac.sh` (vorher `rustup target add aarch64-apple-darwin x86_64-apple-darwin`).

## Herkunft

Strecken, Gleiter, Musik und Geräusche sind für dieses Spiel entstanden, Texturen und Himmel sind mit KI gemalt. Verwendete Instrumentaufnahmen stehen in [HERKUNFT.txt](assets/sound/HERKUNFT.txt) (Schlagzeug: MuldjordKit von Lars Muldjord / DrumGizmo, CC BY 4.0). Schrift: Saira, [SIL Open Font License](assets/fonts/OFL.txt).
