![Jetblade](assets/brand/compact.png)

# Jetblade · Racing Experience Update

**v0.3.0 · Fl0wb0b & HWK**

Jetblade ist ein futuristisches Rennspiel mit 30 Schwebegleitern. Flieg über die offene See, halte in der Röhre die Linie und nutze den Windschatten vor der nächsten Kurve. Du kannst allein fahren oder dir im lokalen Duell einen Bildschirm mit einem zweiten Piloten teilen.

![Titelschirm mit Versionskennung](docs/rc1/Titel.png)

[Änderungen](CHANGELOG.md) · [Einschränkungen](docs/release/EINSCHRAENKUNGEN.md) · [Fehler melden](docs/release/FEHLERMELDUNG.md)

## Entpacken und starten

| System | Download | Start |
|---|---|---|
| Windows 10 oder 11, x64 | [Jetblade-windows.zip](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-windows.zip) | Entpacken, `Jetblade.exe` öffnen. Bei der Warnung „Weitere Informationen“, dann „Trotzdem ausführen“. |
| Mac ab macOS 11, Apple Silicon und Intel | [Jetblade-mac.zip](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-mac.zip) | `Jetblade.app` öffnen. Beim ersten Mal unter „Datenschutz & Sicherheit“ auf „Dennoch öffnen“ klicken. |
| Linux x64, ab glibc 2.35 | [Jetblade-linux.tar.gz](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-linux.tar.gz) | `tar -xzf Jetblade-linux.tar.gz`, dann `./Jetblade-linux/jetblade`. Benötigt ALSA (`libasound2`) und `libudev1`. |

Alle Systeme brauchen einen Grafiktreiber mit OpenGL 3.3. Die Warnungen erscheinen, weil das Spiel nicht signiert ist. Sichere vor dem ersten Start einen vorhandenen Spielstand, denn 0.3.0 verwendet denselben Speicherort wie ältere Versionen.

Eine Taste oder ein Klick öffnet das Hauptmenü. Für die erste Fahrt empfehlen wir **Einzelrennen → Gleiter → Tuning → Weite See** und die KI-Stufe **Novize**.

## Sechs Spielmodi

| Modus | Aufgabe |
|---|---|
| Cup fahren | Sammle über vier Rennen Punkte. Ab Lauf zwei gibt die letzte gültige Rennwertung die nächste Startaufstellung vor. |
| Einzelrennen | Fahre drei Runden im Feld. Wähle eine feste Strecke oder eine zufällig erzeugte Bahn. |
| Zeitfahren | Fahre allein drei Runden auf einem festen Kurs. Mit passendem gespeichertem Geist kannst du deine Fahrt vergleichen. |
| Abräumer | 30 Gleiter, niemand kommt zurück, der Letzte gewinnt. Du startest mit 60 Sekunden, jeder Rausgekickte bringt 15 dazu, in einer Serie 30. Auch die Gegner kicken sich gegenseitig raus. |
| Duell zu zweit | Fahrt im geteilten Bild gegeneinander und gegen die KI. Auch zwei identische Gleiter sind möglich. |
| Mehrspieler | Bis zu acht Spieler fahren über Netzwerk oder Internet gegeneinander, auf Wunsch mit KI-Gegnern. |

| Startmenü | Gleiterwahl |
|---|---|
| ![Einzelrennen im Hauptmenü](docs/rc1/Menue.png) | ![Pilot und Gleiter im Hangar](docs/rc1/Hangar.png) |
| **Cup-Auswahl** | **Rennen in Dockfieber** |
| ![Kiesel-Cup](docs/rc1/Auswahl.png) | ![Renn-HUD mit Streckenkarte](docs/rc1/Rennen.png) |

Im Hangar wählst du Pilot und Gleiter. Der Tuningregler gewichtet Beschleunigung links und Höchsttempo rechts. Das Datenblatt beschreibt den Antrieb. Boost, Drift und Streckenverlauf beeinflussen dein tatsächliches Tempo.

![Alle 30 Gleiter](docs/gleiter.jpg)

![Die zwölf Strecken](docs/strecken.jpg)

![Start und Rennen](docs/rennen.jpg)

| Cup | Reihenfolge der zwölf festen Strecken |
|---|---|
| Kiesel-Cup | Weite See · Lagunenring · Zunderschleife · Dockfieber |
| Prisma-Cup | Treibinsel · Nadelöhr · Tiefenrausch · Mesasprung |
| Orkan-Cup | Kranballett · Blitzableiter · Polarkrone · Sturmauge |

## Bedienung

Mit Pfeilen oder WASD navigieren, mit Enter oder Leertaste bestätigen, mit Esc oder Rücktaste zurückgehen. Am Pad entsprechen dem die Richtungstasten bzw. der linke Stick, A und B. Die Pad-Bezeichnungen folgen der Xbox-Anordnung. Am Rennstart schaltet Tab bzw. Y die Präsentation weiter. Enter, A oder ein Klick überspringt das Intro.

| Aktion | Allein | Duell P1 | Duell P2 | Gamepad |
|---|---|---|---|---|
| Gas / Bremse | W / S oder ↑ / ↓ | W / S | ↑ / ↓ | A oder RT / X oder LT |
| Lenken | A / D oder ← / → | A / D | ← / → | Linker Stick oder Steuerkreuz |
| Boost | Leertaste | Leertaste | Enter | B |
| Luftbremse links / rechts | Q / E | Q / E | Komma / Punkt | LB / RB |
| Rammen | Luftbremse doppelt | Q oder E doppelt | Komma oder Punkt doppelt | LB oder RB doppelt |
| Drehangriff | F | F | Minus | Y |
| Nase heben / senken | S oder ↓ / Umschalt | S / X | ↓ / M | Linker Stick vertikal |
| Pause | Esc | Esc | Esc | Start |

**Angreifen:** Leuchtet dein Rand, machst du dort Schaden. Die gehaltene Luftbremse schneidet mit einer roten Klinge auf ihrer Seite, Rammen trifft härter, der violette Ring des Drehangriffs trifft rundum.

**In der Kurve** lenkst du mit Luftbremse ein. Halte den Drift und lass die Luftbremse für einen Schub los. Ab Runde zwei kostet jeder Boost Energie. Grüne Streifen laden die Energie auf. Rote Blinkmarkierungen warnen vor fehlenden Banden. Im Flug hebt eine angezogene Nase den Gleiter länger an. C wechselt im Rennen die Kamera, V den Look.

### Duell am selben Bildschirm

![Duell über Weite See mit beiden Rennanzeigen](docs/rc1/Duell.png)

P1 fährt oben, P2 unten. Im Hangar bestätigt P1 mit Leertaste und P2 mit Enter. Bei einem angeschlossenen Pad steuert es P2, P1 nutzt die Tastatur. Mit zwei Pads können beide am Controller fahren. Wer ausscheidet oder zuerst ankommt, kann in seinem Ausschnitt den noch aktiven Mitspieler verfolgen. Die Hilfeseite fasst Solo und P1 zusammen. Im Duell gilt die eigene P1-Spalte oben.

### Mehrspieler über Netzwerk und Internet

| Lobby | Rennen |
|---|---|
| ![Lobby mit drei Spielern](docs/lobby.jpg) | ![Netzwerkrennen mit Namen über den Gleitern](docs/netzrennen.jpg) |

Es gibt keinen Server und kein Konto. Einer erstellt die Lobby, die anderen treten mit seiner IP-Adresse bei. Alle brauchen dieselbe Spielversion.

1. **Im selben Netzwerk:** Der Host wählt **Mehrspieler → Lobby erstellen** und gibt die angezeigte IPv4-Adresse weiter. Fragt die Firewall nach, Jetblade für private Netzwerke erlauben.
2. **Übers Internet:** Der Host leitet im Router UDP-Port 47800 auf seinen Rechner weiter und gibt seine öffentliche IP-Adresse weiter. Ein DynDNS-Name geht auch. Die Gäste brauchen keine Freigabe.
3. **Wenn das nicht geht**, etwa bei DS-Lite oder im Mobilfunk: IPv6-Adresse des Hosts verwenden und den Port in der IPv6-Firewall des Routers öffnen, oder ein gemeinsames VPN wie Tailscale oder ZeroTier.

Der Host rechnet das gültige Rennen, alle anderen werden laufend darauf abgeglichen. Eingaben wirken bei allen gleich spät, auch beim Host. Der Vorlauf richtet sich nach der langsamsten Leitung und liegt zwischen 17 und 75 Millisekunden. Bricht eine Verbindung ab, fährt die KI weiter, bis der Spieler zurück ist. Schließt der Host das Spiel, endet das Rennen für alle. Netzwerkrennen zählen nicht für Bestzeiten.

Die Verbindung ist nicht verschlüsselt. Gib deine Adresse nur Leuten, denen du vertraust.

Alle übrigen Bilder stammen aus v0.2.0-rc.1 mit demselben Spielcode, aufgenommen mit einem separaten Offscreen-Treiber, Mesa llvmpipe und vorgegebenen Eingaben bzw. Prüfansichten.

## Einstellungen und Präsentation

Die Einstellungen erreichst du aus dem Hauptmenü und der Rennpause. Die ersten vier Seiten wechselst du mit Tab oder Y. **Titel & Menü** öffnest du durch Anklicken oder über M bzw. die westliche Pad-Taste X.

| Seite | Optionen |
|---|---|
| Spiel | Musik und Geräusche, Grafik **Schnell / Ausgewogen / Schön**, Look **Klar / Plakat / Beton / Glas**, Kamera **Nah / Weit / Cockpit**, Vollbild und Bewegungsreduktion |
| Renn-HUD | Klassisch, Modern oder Minimal. Größe, Hintergrund und Schrift getrennt einstellen, Minimap, Rennmeldungen und Animationen schalten. |
| Effekte | Geschwindigkeitseffekte, dynamisches Sichtfeld, Triebwerksspuren und Kollisionspartikel |
| Präsentation | Vollständig, Kompakt oder Minimal als Vorlage. Einzeländerungen ergeben ein individuelles Profil für Intro, Aufstellung, Fahrer, Countdown, Zieleinlauf und Siegerehrung. |
| Titel & Menü | Vollständig, Kompakt oder Minimal für den Hintergrund. Attract Mode und Wartezeit separat wählen. |

**Attract Mode** startet nur am fokussierten Titelbildschirm. Standardmäßig beginnt nach 30 Sekunden ohne Eingabe ein KI-Rennen. Alternativ sind 15, 60 oder 120 Sekunden wählbar. Die Demo endet spätestens nach 45 Sekunden. Ein Tastendruck führt zum Titel zurück, ein weiterer ins Menü. Die Demo hat keinen Zugriff auf persönliche Bestzeiten, Ghost-Aufzeichnung oder Cup-Punkte. Bei reduzierter Bewegung bleiben Titel und Menü statisch. Die separat aktivierte Demo nutzt dann eine ruhige Kamera. Wer überhaupt kein Demorennen möchte, schaltet den Attract Mode aus.

## Spielstand

Windows speichert unter `%APPDATA%\Jetblade\spielstand.json`. Die Datei enthält die persönlichen Einstellungen, Gleiter und Tuning, Rekorde, Ghost-Daten und beste Cup-Platzierungen. Eine laufende Meisterschaft lässt sich nach Programmende nicht aus dieser Datei fortsetzen. Ältere Dateien erhalten Vorgaben für fehlende Felder. Bei beschädigten Daten versucht das Spiel, gültige Einträge zu retten und die defekte Quelle vor dem Ersetzen als `.bak` zu sichern. Eine alte Datei aus dem Ordner `Glassturm` kann als Rückfall dienen.

Der Speicherpfad auf macOS ist `~/Library/Application Support/Jetblade/spielstand.json`, unter Linux `~/.local/share/Jetblade/spielstand.json`. Unterschiedliche Installationsordner trennen Spielstände nicht.

## Aus dem Quellcode bauen

Für den Windows-Build brauchst du den Quellcheckout, [Rust](https://rustup.rs) mit x64-MSVC-Toolchain, Visual Studio Build Tools mit C++ und Windows SDK. Im Projektstamm in der x64 Developer PowerShell ausführen.

```powershell
cargo check --locked
cargo test --locked
cargo test --release --locked
cargo run --release --locked
```

Fertige Pakete baut GitHub Actions über `.github/workflows/bauen.yml`. Auf dem Mac geht es auch mit `bash paket/mac.sh`, unter Linux mit `bash paket/linux.sh`. Linux braucht dafür `pkg-config`, `libasound2-dev` und `libudev-dev`.

**Plattformstand** · Die Pakete für Windows, macOS und Linux werden automatisch gebaut und getestet. Eine manuelle Abnahme auf echten Geräten steht noch aus. Die Mac-App ist nicht von Apple notarisiert.

## Herkunft und Lizenzen

**Fl0wb0b & HWK**

Das ursprüngliche Jetblade stammt von Fl0wb0b. Strecken, Gleiter, Musik und Geräusche wurden laut ursprünglicher Projektbeschreibung für dieses Spiel entwickelt. Texturen und Himmel wurden mit KI gemalt. Die [Aufnahmehinweise](assets/sound/HERKUNFT.txt) nennen MuldjordKit von Lars Muldjord / DrumGizmo, SFZ-Fassung von kinwie, bearbeitet unter CC BY 4.0, sowie Gitarren und Bass von Karoryfer Samples unter CC0. Die Schrift Saira stammt von The Saira Project Authors und steht unter der [SIL Open Font License 1.1](assets/fonts/OFL.txt).

[Rechte und Ressourcen](docs/release/LIZENZEN.md) · [Drittanbieterhinweise](docs/release/DRITTANBIETER.txt). Zusätzliche Hinweise für [macOS und Linux](docs/release/DRITTANBIETER-MAC-LINUX.txt). Für den Gesamtcode und die Projektgrafiken ist keine eigene Projektlizenz ausgewiesen.
