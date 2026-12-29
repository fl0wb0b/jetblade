# Interne Abnahme · Jetblade v0.2.0-rc.1

**Racing Experience Update · Fl0wb0b & HWK**

Jeder Prüfer verwendet eine eigene Kopie. Testet dasselbe ZIP und vergleicht vorab die Prüfsumme. Tragt je Abschnitt bestanden, Fehler-ID oder offen ein. Ein offener Punkt zählt nicht als bestanden.

| Testlauf | Eintrag |
|---|---|
| Prüfer, Datum, Dauer | |
| ZIP-Name und SHA-256 | |
| Bauart, HEAD und Tree laut BUILD.txt | |
| Windows-Edition, Build und Architektur | |
| CPU, RAM, GPU, VRAM, Grafiktreiber | |
| Auflösung, Skalierung, Hz, Monitore | |
| Eingabegeräte, Anschlussart und Audiogerät | |
| Testkonto, Spielstandquelle, Sicherung | |

**Abbruchregel** · Bei Startblockade, Datenverlust, falscher Zuordnung von Fahrern oder Beschädigung der Wertung den betroffenen Lauf anhalten. Beweise und Sicherung behalten. Eine [Fehlermeldung](FEHLERMELDUNG.md) anlegen und die Entscheidung gemeinsam treffen. Für beschädigte Testdaten nur Kopien verwenden.

## 1 · Entpacken und erster Eindruck

- [ ] Auf einem Windows-x64-System ohne Entwicklungsumgebung in einen frischen Ordner mit Leerzeichen entpacken. Keine Dateien aus einem Checkout ergänzen. Auch aus einem anderen Arbeitsverzeichnis starten. Kein Hinweis auf fehlende Laufzeitbibliotheken.
- [ ] Nach Möglichkeit ein getrenntes Benutzerkonto verwenden. Andernfalls zuerst die vorhandene Datei `%APPDATA%\Jetblade\spielstand.json` bei geschlossenem Spiel sichern.
- [ ] Titel, Logo, Version `v0.2.0-rc.1`, siebenstellige Git-Kennung gemäß BUILD.txt und die beiden Namen prüfen. Die erste Taste öffnet nur das Menü. Im Menü stimmt die Kennung überein.
- [ ] Ohne Anleitung ein Einzelrennen finden und starten. Verständlichkeit, Lesbarkeit, störende Wartezeiten und ersten Eindruck in eigenen Worten notieren.

## 2 · Titel, Menü und Anzeige

- [ ] Alle neun Ziele per Tastatur, Maus und Controller ansteuern. Rasch wechseln, Taste halten, außerhalb einer Schaltfläche loslassen und zurückgehen. Keine Doppelbestätigung. Beenden zum Schluss prüfen.
- [ ] Alle Menüprofile und Bewegungsreduktion testen. Reduzierte Bewegung hält auch den vollständigen Titel ruhig. In der Pause Einstellungen ändern, zurückkehren und denselben Rennstand fortsetzen.
- [ ] Auf dem Titel 15, 30, 60 und 120 Sekunden Wartezeit prüfen. Bei deaktivierter Demo sowie in Untermenüs darf keine neue Demo beginnen. Aktive Demo regulär enden lassen, mit Taste, Klick und Pad abbrechen. Die nächste Aktion braucht eine neue Eingabe.
- [ ] **Isolation** · Einstellungen zuerst speichern und Spiel schließen. Den Dateihash mit `Get-FileHash "$env:APPDATA\Jetblade\spielstand.json"` festhalten. Neu starten. Nur Titel und Demos durchlaufen, mehrmals abbrechen, Alt+Tab testen und einmal während der Demo schließen. Hash erneut vergleichen. Bei vorher leerem Testkonto darf durch die Demo keine Datei entstehen.
- [ ] Fenster vergrößern, Vollbild umschalten, Fokus wechseln und zurückholen. Spiel bei normaler sowie hoher DPI-Skalierung und nach Möglichkeit mit zweitem Bildschirm verwenden. Keine verdeckten Tasten oder ungewollte Bestätigung.
- [ ] Musik und Geräusche getrennt absenken. Vom Titel in eine Demo, ins Rennen, in die Pause und zurück wechseln. Kein Doppelton, kein im Menü laufender Rennmotor. Mit angeschlossenem Audiogerät erneut starten.

## 3 · Vom Hangar zum Ziel

- [ ] Zwischen mehreren Piloten wechseln. Karte, Modell, Werte und Abstimmung müssen zusammenpassen. Beide Tuning-Enden und Rücksetzen prüfen. Auswahl, Kursvorschau, Setup und Zurück-Navigation kontrollieren.
- [ ] **Einzelrennen** · Drei Runden auf Weite See, dann eine Zufallsbahn. Geradeauslauf, Luftbremse, Drift, Energie und Boost ab Runde zwei bewerten. Prüfen, ob Lenkeingaben nach Pause oder Fokusverlust hängen bleiben.
- [ ] **Zeitfahren** · Einen festen Kurs allein beenden, denselben Kurs erneut fahren. Rekord, Geist und Zeitdifferenz prüfen. Ein langsamerer Lauf darf den besseren Wert nicht ersetzen. Keine Gegner oder zufällige Bahn.
- [ ] **Abräumer** · Die Anzeige beginnt mit 60 Sekunden. Einen Gegner ausschalten: Zähler und Restzeit steigen, zwei kurz hintereinander bringen das Doppelte. Bis zum Ablauf der Uhr spielen und Wertung mit dem Zähler vergleichen.
- [ ] Intro einmal komplett ansehen, dann Teilabschnitte weiterschalten und einmal überspringen. Beide Countdowns und alle drei Präsentationsprofile prüfen. Der Rennstart darf sich nicht verdoppeln. Rennanalyse, Zeiten und Platz nach der Auslaufphase vergleichen.
- [ ] Alle drei HUD-Stile testen, Kontrast, Minimap, Effekte und Kamera ändern. Prüfen, ob Kurven, Sprünge, Loopings und schnelle Richtungswechsel gut lesbar bleiben.

## 4 · Vollständige Meisterschaft

**Cup fahren → Kiesel-Cup**. Vor dem Weiterklicken den eigenen Rang, die ersten drei Plätze und die Gesamtpunkte festhalten. Den ersten Lauf regulär abschließen. Beim zweiten Lauf einmal neu starten und dieselbe Startfolge prüfen. Ein Cup-Neustart kostet einen Versuch.

| Lauf | Startplatz | Zielplatz | Punkte im Lauf | Gesamt | Folgeaufstellung korrekt? |
|---|---|---|---|---|---|
| Weite See | | | | | |
| Lagunenring | | | | | |
| Zunderschleife | | | | | |
| Dockfieber | | | | | Endstand |

- [ ] Ab Lauf zwei stimmt die Startaufstellung mit dem letzten gewerteten Rennen überein, auch bei abweichendem Cup-Führenden. Beim Durchblättern der Anzeigen bleiben die Punkte gleich. Die ersten drei Plätze eines gewerteten Laufs geben 60, 52 und 46 Punkte.
- [ ] Alle vier Läufe abschließen. Cup-Endstand und Podium vergleichen. Siegerehrung erneut öffnen, Cup beenden und neuen Cup starten. Es werden keine Punkte des alten Cups übernommen.

## 5 · Zwei Spieler und Gerätewechsel

- [ ] **Duell zu zweit** · Erst Tastatur und ein Pad, dann zwei Pads. Bei nur einem Pad fährt P2 damit. Im Hangar gleiches Modell mit unterschiedlicher Abstimmung bestätigen. Beide Piloten bleiben im Startfeld.
- [ ] P1 oben und P2 unten getrennt steuern. Im Tastaturduell P1 mit WASD und S/X im Flug, P2 mit Pfeilen und ↓/M im Flug. Kamera, Rennanzeige und Auswertung bleiben dem richtigen Fahrer zugeordnet.
- [ ] Nacheinander beide Controller im Rennen abziehen und wieder verbinden. Reihenfolge variieren, Pause aufrufen. Das verbliebene Pad darf keinen Fahrerwechsel auslösen.
- [ ] P1 zuerst ausscheiden lassen, dann in einem neuen Lauf P2 zuerst ins Ziel bringen. Die jeweilige Zuschaueransicht folgt dem noch aktiven Gegenüber. Bis zur Auswertung bleiben beide Ansichten stabil.

## 6 · Kompatibilität und längerer Lauf

- [ ] Mit Kopie einer älteren Datei starten. Unveränderte Bestzeiten, Ghost, Gleiter und Cup-Platzierungen prüfen. Optionen ändern, regulär beenden und erneut öffnen. Die neuen Optionen bleiben erhalten.
- [ ] Optional im isolierten Testkonto einen ungültigen Feldwert in einer Kopie ausprobieren. Nach einem Speichervorgang vorhandene gültige Rekorde und Sicherung der beschädigten Quelle prüfen.
- [ ] Mindestens 45 Minuten als vorgeschlagene Testdauer einplanen. Zwischen den gleichen Strecken, Hangar, Rennen, Menüs und mehreren vollständigen und abgebrochenen Demos wechseln. Immer wieder zur gleichen Ansicht zurückkehren. Messwerte mit derselben Grafikstufe erfassen.

| Stichprobe | Szene / Profil | FPS oder Bildzeit | Prozess-RAM | Dedizierter GPU-Speicher | Auffälligkeit |
|---|---|---|---|---|---|
| Erster Start | | | | | |
| Nach Aufwärmen | | | | | |
| 15 min | | | | | |
| 30 min | | | | | |
| 45 min / Rückkehr | | | | | |

Beim Vergleich auf anhaltendes Wachstum in derselben Szene, lange Einzelbilder, Audioabbrüche oder Abstürze achten. Fehlende Messwerte als „nicht messbar“ markieren. Subjektives Fahrgefühl und Vorschläge getrennt von reproduzierbaren Fehlern festhalten.

## Ergebnis

| Entscheidung | Fl0wb0b | HWK |
|---|---|---|
| Datum und getesteter Hash | | |
| Offene Prüfungen / Fehler-IDs | | |
| Eindruck und Verbesserungsvorschläge | | |
| Intern angenommen / Nachtest / gesperrt | | |

Eine interne Annahme veröffentlicht nichts. Die Entscheidung über Korrekturen und die spätere Veröffentlichung trifft die Projektleitung gesondert.
