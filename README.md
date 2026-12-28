![Jetblade](assets/brand/compact.png)

# Jetblade · Racing Experience Update

**v0.2.0-rc.1 · Interne Abnahme durch Fl0wb0b & HWK**

Jetblade ist ein futuristisches Rennspiel mit 30 Schwebegleitern. Flieg über die offene See, halte in der Röhre die Linie und nutze den Windschatten vor der nächsten Kurve. Du kannst allein fahren oder dir im lokalen Duell einen Bildschirm mit einem zweiten Piloten teilen.

![Titelschirm mit Versionskennung](docs/rc1/Titel.png)

[Kurzanleitung](docs/release/KURZANLEITUNG.md) · [Änderungen seit v0.1.1](CHANGELOG.md) · [Einschränkungen](docs/release/EINSCHRAENKUNGEN.md) · [Abnahme](docs/release/ABNAHME.md) · [Fehler melden](docs/release/FEHLERMELDUNG.md)

## Entpacken und starten

1. Verwende das intern bereitgestellte Windows-x64-Archiv. Vergleiche seine SHA-256-Prüfsumme mit der zugehörigen Prüfliste. Die Datei `BUILD.txt` im Archiv nennt Bauart, Commit und Git-Tree.
2. Entpacke den ganzen Ordner. Wenn schon ein Spielstand existiert, sichere ihn vor dem ersten Start bei geschlossenem Spiel. Der RC verwendet denselben Speicherort wie ältere Versionen.
3. Öffne `Jetblade.exe`. Zum Spielen brauchst du weder Rust noch Cargo oder Git. Zielumgebung sind Windows 10 oder 11 x64 und ein Grafiktreiber mit OpenGL 3.3. Prüfe bei einer Warnung zuerst die Herkunft und die Prüfsumme.
4. Eine Taste oder ein Klick öffnet das Hauptmenü. Die Version mit dem kurzen Git-Stand steht rechts unten auf beiden Bildschirmen. Für die erste Fahrt empfehlen wir **Einzelrennen → Gleiter → Tuning → Weite See** und die KI-Stufe **Novize**.

Die [öffentlichen Versionen](https://github.com/fl0wb0b/jetblade/releases) und die bisherigen Downloads für [Windows](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-windows.zip) und [Mac](https://github.com/fl0wb0b/jetblade/releases/latest/download/Jetblade-mac.zip) bleiben getrennt vom internen RC.

## Fünf Spielmodi

| Modus | Aufgabe |
|---|---|
| Cup fahren | Sammle über vier Rennen Punkte. Ab Lauf zwei gibt die letzte gültige Rennwertung die nächste Startaufstellung vor. |
| Einzelrennen | Fahre drei Runden im Feld. Wähle eine feste Strecke oder eine zufällig erzeugte Bahn. |
| Zeitfahren | Fahre allein drei Runden auf einem festen Kurs. Mit passendem gespeichertem Geist kannst du deine Fahrt vergleichen. |
| Abräumer | Schalte innerhalb von 150 Sekunden möglichst viele Gegner aus. |
| Duell zu zweit | Fahrt im geteilten Bild gegeneinander und gegen die KI. Auch zwei identische Gleiter sind möglich. |

| Startmenü | Gleiterwahl |
|---|---|
| ![Einzelrennen im Hauptmenü](docs/rc1/Menue.png) | ![Pilot und Gleiter im Hangar](docs/rc1/Hangar.png) |
| **Cup-Auswahl** | **Rennen in Dockfieber** |
| ![Kiesel-Cup](docs/rc1/Auswahl.png) | ![Renn-HUD mit Streckenkarte](docs/rc1/Rennen.png) |

Im Hangar wählst du Pilot und Gleiter. Der Tuningregler gewichtet Beschleunigung links und Höchsttempo rechts. Das Datenblatt beschreibt den Antrieb. Boost, Drift und Streckenverlauf beeinflussen dein tatsächliches Tempo.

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

**In der Kurve** lenkst du mit Luftbremse ein. Halte den Drift und lass die Luftbremse für einen Schub los. Ab Runde zwei kostet jeder Boost Energie. Grüne Streifen laden die Energie auf. Rote Blinkmarkierungen warnen vor fehlenden Banden. Im Flug hebt eine angezogene Nase den Gleiter länger an. C wechselt im Rennen die Kamera, V den Look.

### Duell am selben Bildschirm

![Duell über Weite See mit beiden Rennanzeigen](docs/rc1/Duell.png)

P1 fährt oben, P2 unten. Im Hangar bestätigt P1 mit Leertaste und P2 mit Enter. Bei einem angeschlossenen Pad steuert es P2, P1 nutzt die Tastatur. Mit zwei Pads können beide am Controller fahren. Wer ausscheidet oder zuerst ankommt, kann in seinem Ausschnitt den noch aktiven Mitspieler verfolgen. Die Hilfeseite fasst Solo und P1 zusammen. Im Duell gilt die eigene P1-Spalte oben.

Alle sechs Bilder stammen aus dem RC-Spielcode mit einem separaten Offscreen-Treiber, Mesa llvmpipe und vorgegebenen Eingaben bzw. Prüfansichten. Sie zeigen den lokalen Index auf `ce80f71`. Bei einem späteren Build aus einem autorisierten RC-Commit ändert sich der Git-Zusatz.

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

Der interne Paketbau verwendet im Quellcheckout `paket/Build-RC.ps1` und den geprüften Tree aus `TREE.txt` des Installationspakets. Die Build-Werkzeuge und Quellen sind im Spielarchiv entbehrlich. Der Git-Zusatz kennzeichnet bei Vorabständen HEAD. Änderungen im Index sind über den zusätzlichen Tree in `BUILD.txt` nachvollziehbar.

**Plattformstand** · Windows x64 ist das Abnahmeziel. Der GNU-Prüfbau entstand unter Linux. Native MSVC-Tests und die manuelle Abnahme sind gesondert durchzuführen. Für macOS Intel und Apple Silicon liegen Rust-Typprüfungen vor. Der bestehende Mac-Weg nutzt `rustup target add aarch64-apple-darwin x86_64-apple-darwin` und `bash paket/mac.sh` auf einem Mac. Das Skript setzt als Deployment-Ziel macOS 11. Die bisherige App ist nicht von Apple notarisiert. Linux wurde in einer separaten X11-Konfiguration geprüft. Mac- und Linux-Portierung und Abnahme verbleiben bei Fl0wb0b.

## Herkunft und Lizenzen

**Fl0wb0b & HWK**

Das ursprüngliche Jetblade stammt von Fl0wb0b. Strecken, Gleiter, Musik und Geräusche wurden laut ursprünglicher Projektbeschreibung für dieses Spiel entwickelt. Texturen und Himmel wurden mit KI gemalt. Die [Aufnahmehinweise](assets/sound/HERKUNFT.txt) nennen MuldjordKit von Lars Muldjord / DrumGizmo, SFZ-Fassung von kinwie, bearbeitet unter CC BY 4.0, sowie Gitarren und Bass von Karoryfer Samples unter CC0. Die Schrift Saira stammt von The Saira Project Authors und steht unter der [SIL Open Font License 1.1](assets/fonts/OFL.txt).

[Rechte und Ressourcen](docs/release/LIZENZEN.md) · [Drittanbieterhinweise](docs/release/DRITTANBIETER.txt). Für den Gesamtcode und die Projektgrafiken ist im geprüften Stand keine eigene Projektlizenz ausgewiesen. Die interne Fassung ist nicht zur Weitergabe freigegeben.
