# Jetblade 0.3.0 · Mehrspieler, neue Welten und Sound

**29. Dezember 2026** · Vergleich mit [v0.2.0](https://github.com/fl0wb0b/jetblade/compare/v0.2.0...v0.3.0)

- **Mehrspieler:** Lobby für bis zu acht Spieler, Beitritt per IP-Adresse im eigenen Netz oder übers Internet, ohne Server und Konto. Der Host hat keinen Vorteil bei der Eingabe, Abweichungen werden laufend korrigiert. Bei Verbindungsabbruch übernimmt die KI. [#12](https://github.com/fl0wb0b/jetblade/issues/12)
- Adressen lassen sich aus der Zwischenablage einfügen und kopieren.
- Im Abräumer gewinnt jetzt der Letzte: 30 Gleiter, niemand kommt zurück. Auch die Gegner kicken sich gegenseitig raus, eine Rangliste zeigt laufend, wer wie viele hat. Du startest mit 60 Sekunden, jeder Rausgekickte bringt 15 dazu, in einer Serie 30. Bist du zerstört oder ist die Uhr leer, ist der Lauf vorbei. Es zählt auch, wen du von der Bahn stößt. Der Modus mit festen 150 Sekunden entfällt, sein Bestwert bleibt im Spielstand.
- Angriffe leuchten: Bei der Luftbremse fährt links oder rechts eine rote Klinge aus, beim Drehangriff legt sich ein violetter Ring um den Gleiter. Auch bei Gegnern sieht man so, wo es gefährlich ist. Die gehaltene Luftbremse macht jetzt Schaden auf ihrer Seite, halb so viel wie Rammen.
- Ton im Rennen: Tunnel und Röhren hallen, das Triebwerk hat einen hörbaren Brenner und zündet nach dem Rollen neu. An der Wand gibt es je nach Wucht einen leichten Schlag oder einen harten Einschlag auf der richtigen Seite, danach schrammt Metall, solange der Kontakt dauert.
- Die KI fährt menschlicher. Sie sucht sich freie Spuren, hält in Kurven Abstand zur Bande, nutzt Windschatten und zündet den Boost auf freier Gerade. Dafür hat jeder Fahrer gute und schlechte Phasen und macht Fehler, auf Novize öfter, auf Meister selten. Das Tempo des Feldes bleibt je Stufe gleich.
- Effekte sind neu gebaut: Flammen mit Struktur, Druckwelle beim Boost, Funkenregen und Rauch bei Bande und Rempler, Explosionen mit Feuerball und Lichtblitz, Rauchfahne bei wenig Energie. Schnee, Sand, Regen und Glut ziehen am Fahrer vorbei, im Gewitter schlagen Blitze ein. Die Einstellungen für Tempo, Spuren und Kollisionen und die Bewegungsreduktion gelten weiter.
- Startampel mit fünf Lampen am Tor, am Startfeld und in der Anzeige. Sie schließt von außen nach innen und springt zum Start auf Grün.
- Anzeigen im Rennen: Energie mit Marken je Boost, Vorder- und Hintermann mit Abstand, Pfeil beim Platzwechsel, ansteigende Tempoleiste, Warnpfeile für Gegner dicht im Rücken. Gleiter direkt vor der Kamera werden durchscheinend.
- Licht und Oberflächen sind neu: Schatten reichen 700 statt 105 Meter weit, Ecken und Auflagen dunkeln natürlich ab, die Sonne wirft Strahlen, Fahrbahn, Fels und Eis haben echte Struktur. Gezeichnet wird nur noch, was im Bild liegt. In der niedrigsten Grafikstufe bleiben Fernschatten, Abdunklung und Strahlen aus.
- Alle zwölf Strecken haben eine neue Kulisse und je ein eigenes Wahrzeichen, zum Beispiel Leuchtturm, Riesenrad, Eisnadel mit Öhr oder Sturmauge. Dazu kommen neue Tore, Lichtmasten, Fahnen und ein sichtbarer Unterbau. Streckenverlauf und Fahrverhalten bleiben gleich, Rekorde und Geister gelten weiter.
- Alle 30 Gleiter sind neu modelliert: geformte Kufen und Triebwerke statt Quadern, Lufteinlässe, Flügel mit Klappen, Plattenfugen, Kühlschlitze und Startnummern. Jede der sechs Grundformen hat fünf verschiedene Ausstattungen und Lackierungen. Am Fahrverhalten ändert sich nichts.
- Der Tuning-Regler ist wieder eine echte Wahl. Beschleunigung bringt nach Start, Kurven und Treffern spürbar mehr, Höchsttempo etwas weniger. Die Mittelstellung fährt sich wie bisher. [#14](https://github.com/fl0wb0b/jetblade/issues/14)

# Jetblade · Racing Experience Update

**v0.2.0 · 28. Dezember 2026**

Vergleich mit der letzten öffentlichen Version [v0.1.1](https://github.com/fl0wb0b/jetblade/releases/tag/v0.1.1) auf `99baae379a9ba34d51397dc19dd31584b88ca75f`. Die zehn integrierten Pakete reichen bis [main auf ce80f71](https://github.com/fl0wb0b/jetblade/compare/99baae379a9ba34d51397dc19dd31584b88ca75f...ce80f71bcef962fa07be1a4f681f8f8ec321da26). Die Nummern in Klammern verweisen auf die Nachweise unten.

Die fünf Modi, 30 Gleiter und zwölf festen Strecken gab es bereits in v0.1.1. Dieser Stand verändert vor allem Auswahl, Darstellung, Rückmeldung und den Ablauf eines Rennwochenendes.

## Plattformen

- Neben Windows und macOS gibt es erstmals ein Paket für Linux x64 mit X11 und Wayland. Spielcode und Regeln entsprechen v0.2.0-rc.1.

## Spielerlebnis

- Im Hangar wählst du aus 30 Pilotenkarten. Das 3D-Modell und die Werte für Zieltempo, Beschleunigung, Boost, Haftung und Panzerung helfen beim Vergleich. Beim Abstimmen verschiebt sich das Verhältnis zwischen Beschleunigung und Höchsttempo. Im Duell bestätigen beide ihre Auswahl getrennt. Auch derselbe Gleiter ist möglich. [5, 6]
- Die Streckenwahl zeigt Verlauf, Höhenunterschiede, Streckenmerkmale, Bestzeiten und eine Vorschau. Die Cup-Ansicht zeigt die vier Läufe in Reihenfolge. Die Zufallsbahn steht in Einzelrennen, Abräumer und Duell zur Verfügung. Beim Zeitfahren führt die feste Strecke direkt zum Start. [7]
- In der Rennpause lassen sich Einstellungen ändern. Wer ins Rennen zurückkehrt, behält den Rennstand. Gehaltene Fahrbefehle und einzelne Tastendrücke werden für beide Fahrer getrennt behandelt. [3, 4]
- Im Cup bestimmt nach dem ersten Rennen die letzte gültige Zielreihenfolge die nächste Startaufstellung. Die Meisterschaftspunkte bestimmen die Gesamtwertung. Ein Neustart oder neuer Versuch behält die Startliste des laufenden Rennens. [8, 9]
- Im Splitscreen folgt der Ausschnitt eines ausgeschiedenen oder bereits angekommenen Spielers dem noch fahrenden Mitspieler. Die eigene Auswertung bleibt zugeordnet. [9]

## Benutzeroberfläche

- Lautstärkeregler lassen sich ziehen. Pfeile und Schalter bedienen sich per Maus, Tastatur oder Controller. Die Anzeige folgt der Eingabe während des Ziehens. [2]
- Das Renn-HUD bietet Modern, Minimal und Klassisch. Tempo, Energie, Boost, Drift, Position, Rundenzeiten, Hinweise und Streckenkarte sind je nach Ansicht unterschiedlich gewichtet. Beim Zeitfahren berücksichtigt die Differenzanzeige den Streckenfortschritt des Geistes. [3]
- Die Deckkraft von Flächen und Text ist getrennt einstellbar. Kartenmarkierungen und Balken bleiben auch bei ausgeblendetem Hintergrund erkennbar. [4]
- Der Titelbildschirm und das Hauptmenü zeigen eine neue Wortmarke, Version und Credits. Alle neun Ziele bleiben direkt erreichbar. Die Auswahl reagiert sofort, der aufwendigere Szenenwechsel wartet kurz auf eine stabile Auswahl. [10]

## Präsentation

- Geschwindigkeit, Boost und Kurvenfahrt beeinflussen Sichtfeld, Luftstrom und Kamerareaktion. Triebwerksspuren, Driftspuren und Funken an Kontakten ergänzen die Fahrt. Der bestehende Jet-Loop reagiert auf Tempo und Boost. [5]
- Vor dem Start gibt es Streckenfahrt, Aufstellung, Fahrerpräsentation und den Übergang in die Startansicht. Die Sequenz lässt sich weiterschalten oder überspringen. Der Countdown bietet eine einfache und eine hybride Darstellung. [8]
- Nach der Fahrt erscheinen Rennwertung und persönliche Analyse. Im Cup kommen Punkte, Zwischenstand und Endstand hinzu. Die Siegerehrung zeigt die Platzierten. Einzelrennen und Duell können bei gültigem Sieger ebenfalls die Siegeransicht zeigen. [8]
- Titel und Hauptmenü kombinieren vorhandene Gleiter, Hangar und Strecken in Echtzeit. Nur vom Titel aus beginnt bei Inaktivität ein KI-Demorennen mit wechselnden Kameras, Fahrern und echten Positionswechseln. Beim Abbruch bleibt die Eingabe auf den Rückweg zum Titel beschränkt. [10]

## Einstellungen

- Musik und Geräusche lassen sich getrennt regeln. Die Regler speichern nach Abschluss der Interaktion. Für das HUD gibt es Größe, Hintergrund, Schrift, Minimap, Rennmeldungen und Animationen. Ältere Deckkraftwerte gelten weiter für die Flächen. [2–4]
- Geschwindigkeitseffekte, dynamisches Sichtfeld, Triebwerksspuren und Kollisionspartikel sind konfigurierbar. Die Bewegungsreduktion dämpft die Darstellung. [5]
- Die Rennpräsentation hat die Vorlagen Vollständig, Kompakt und Minimal sowie individuelle Kombinationen für Intro, Aufstellung, Fahrer, Countdown, Zieleinlauf und Siegerehrung. [8]
- Die Menüqualität ist separat einstellbar. Minimal und reduzierte Bewegung ergeben einen statischen Hintergrund. Die Demo lässt sich separat deaktivieren und wartet 15, 30, 60 oder 120 Sekunden. Vorgabe sind 30 Sekunden, die Laufzeit ist auf 45 Sekunden begrenzt. [10]

## Stabilität

- Die Zeitmessung berücksichtigt den Linienübertritt innerhalb eines Physikschritts. Zurückrutschen und erneutes Überfahren erzeugen keine zusätzliche Runde. Spätere Ausfälle liegen vor früheren. Kurze Bildaussetzer und lange Hänger werden bei der Zeitfortschreibung unterschiedlich behandelt. [1]
- Auch bei gleicher Gleiterwahl im Duell bleiben beide Menschen im Startfeld. Bei getrennten Controllern behält das verbleibende Pad seinen Spieler. Die Zuschaueransicht berücksichtigt ungültige Ziele und Zieleinläufe. [1, 9]
- Zeitfahrrekorde bleiben getrennt von regulären Rennzeiten. Alte Ghost-Aufnahmen dienen bei fehlender exakter Zeit als Näherung. Neue Spielstände werden erst vollständig in eine temporäre Datei geschrieben und dann ersetzt. Beschädigte Einzelwerte können beim Laden verworfen und defekte Quelldateien vor dem Überschreiben gesichert werden. [1, 9]
- Die Cup-Wertung akzeptiert nur vollständige, gültige Platzierungen und verbucht sie einmal. Das Überspringen der Auslaufdarstellung verkürzt die Wertungsfrist nicht. [8, 9]
- Eine Demonstration besitzt ihren eigenen Rennzustand. Sie verändert weder Spielstand noch Rekorde, Ghost, Tuning, Cup oder Spielerauswahl. Fokusverlust beendet die Vorführung. [10]

## Technische Verbesserungen

- Unsichtbare Gleiter und Geister werfen keine Fahrzeugschatten. Der Renderer verwendet vorhandene Geometrie, Partikelpuffer und zwischengespeicherte Karten. Die Vorschau baut Strecken asynchron auf und kann einen passenden Aufbau ins Rennen übernehmen. [1, 3, 5, 7]
- Das Buildskript verarbeitet ausschließlich die 30 nummerierten Pilotenbilder in zwei Größen. Logos und Szenen verwenden eingebettete Ressourcen. Das normale Menü benötigt keine laufende Rennsimulation. [6, 10]
- Die Versionsanzeige stammt aus Cargo und enthält bei Vorabständen im Git-Checkout den kurzen HEAD. Das Mac-Bundle verwendet für die numerischen Felder den Versionskern. [4, 10]
- HBI-REL-001 setzt ausschließlich die Jetblade-Version auf `0.2.0-rc.1`, aktualisiert die Dokumentation und ergänzt Prüf- und Paketwerkzeuge. Kein neuer Spielinhalt oder Eingriff in Spielcode, Abhängigkeiten und Regeln seit `ce80f71`.

## Nachweise im Git-Verlauf

| Nr. | Paket und Commit | Merge | Wesentliche Prüfstellen im Checkout |
|---|---|---|---|
| 1 | HBI Stability Patch · `387e11a` | #1 · `513cc59` | `src/sim.rs`, `src/app.rs`, `src/save.rs`, `src/render.rs` |
| 2 | JB-001 · Settings UI Overhaul · `74b676c` | #2 · `3bd9419` | `src/app/options.rs`, `src/ui.rs` |
| 3 | JB-003 · Racing HUD Overhaul · `43403fe` | #3 · `cc8ea7f` | `src/app/hud.rs`, `src/app/hud/{map,telemetry}.rs` |
| 4 | JB-002 · Menu Improvements, Versioning & HUD Polish · `2eaa5aa` | #4 · `aa4e1fa` | `src/app/pause.rs`, `src/save.rs`, `build.rs`, `paket/mac.sh` |
| 5 | JB-004 · Speed & Visual Effects · `6eb8aaf` | #5 · `a6ad071` | `src/app/effects.rs`, `src/shaders/post.frag`, `src/audio.rs` |
| 6 | JB-005 · Pilot & Ship Selection Overhaul · `e5a4dd7` | #6 · `f8561db` | `pilots.rs`, `src/app/hangar/`, `src/world.rs` |
| 7 | JB-006 · Track & Cup Selection Overhaul · `336281f` | #7 · `cbc54b2` | `src/app/course.rs`, `src/app/course/`, `assets/courses/` |
| 8 | JB-007 · Race Staging & Championship Presentation · `998e1d7` | #8 · `d21ac7a` | `src/app/staging.rs`, `src/app/staging/`, `src/save/presentation.rs` |
| 9 | HBI-RC-001 · Release Stabilization · `c894160` | #9 · `6a6816a` | `src/app/{grid,pads,spectator}.rs`, `src/save/recovery_tests.rs` |
| 10 | JB-007.5 · Main Menu & Title Screen Overhaul · `0952195` | #10 · `ce80f71` | `assets/brand/`, `src/app/arcade.rs`, `src/app/arcade/`, `src/save/arcade.rs` |

Die Reihenfolge folgt den tatsächlichen Merges. JB-003 ging vor JB-002 ein. Der zusätzliche Commit `90eae36` fügte die ursprüngliche Roadmap als Planungsdokument hinzu. Für einen Einzelvergleich im Checkout genügt etwa `git show 387e11a -- src/sim.rs`.
