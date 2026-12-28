# Jetblade – Development Roadmap

> **Status:** Entwurf zur gemeinsamen Abstimmung  
> **Roadmap-Version:** 0.1  
> **Stand der Bestandsaufnahme:** 27.12.2026  
> **Projekt:** [fl0wb0b/jetblade](https://github.com/fl0wb0b/jetblade)  
> **Spielversion zur Bestandsaufnahme:** v0.1.1
>
> Die folgende Planung dokumentiert den damaligen Stand. Der aktuelle interne Kandidat ist [v0.2.0-rc.1](CHANGELOG.md).

## 1. Vision und Entwicklungsziele

Jetblade ist ein schnelles futuristisches Rennspiel mit Schwebegleitern, anspruchsvoller Fahrphysik und lokalem Multiplayer. Ziel ist es, das bestehende Spiel schrittweise zu einem technisch stabilen, spielerisch ausgereiften und eigenständigen Racer weiterzuentwickeln.

Die vorhandene Identität, die Rennphysik, die selbst entwickelten Strecken und Gleiter sowie die bisherigen Grafik- und Audioinhalte bleiben Ausgangspunkt der Weiterentwicklung. Größere Richtungswechsel werden gemeinsam beschlossen. Die Roadmap legt weder einen neuen Grafikstil noch feste Veröffentlichungstermine fest.

**Leitprinzip:** Erst Stabilität und Spielgefühl verbessern, anschließend Präsentation und Spielumfang erweitern. Online-Infrastruktur kommt erst nach einer tragfähigen lokalen Simulation.

## 2. Bestandsaufnahme

Die öffentliche GitHub-API bestätigt den Branch `main` auf Commit [99baae379a9ba34d51397dc19dd31584b88ca75f](https://github.com/fl0wb0b/jetblade/commit/99baae379a9ba34d51397dc19dd31584b88ca75f). Die veröffentlichten Tags sind [v0.1.0](https://github.com/fl0wb0b/jetblade/releases/tag/v0.1.0) und [v0.1.1](https://github.com/fl0wb0b/jetblade/releases/tag/v0.1.1); der jüngste Stand ist v0.1.1. Die nachfolgende Bestandsaufnahme verwendet die Dateien dieses Commits, nicht den noch unintegrierten HBI-Patch.

| Bereich | Bereits vorhanden | Nächster sinnvoller Schritt |
| --- | --- | --- |
| Technische Basis | Rust, Edition 2024; Cargo.lock; eframe/egui und OpenGL-Renderer | Architektur dokumentieren, reproduzierbare Builds und Regressionstests |
| Rennsimulation | Fester 120-Hz-Physiktakt; Boost, Luftbremsen, Rammen, Drehangriff, Drift und Flugmechanik | Zeitmessung, Eingabe- und Kollisionsregressionen; Fahrgefühl auf echten Geräten testen |
| Inhalt | 12 Strecken, 30 Gleiter mit unterschiedlichen Eigenschaften | Inhaltsqualität und bestehendes Balancing prüfen |
| Spielmodi | Cup, Einzelrennen, Zeitfahren, Abräumer, lokales Duell | Bestehende Modi ausreifen, danach gezielt erweitern |
| Gegner | KI-Fahrer, drei Schwierigkeitsgrade (Novize, Profi, Meister), Startfelder mit bis zu 30 Gleitern | Vergleichbare KI-Testläufe und faire Schwierigkeitskurve |
| Eingabe | Tastatur, Gamepad, Zweispieler-Steuerung | Gerätezuordnung, analoge Eingaben, anpassbare Belegung |
| Grafik und Oberfläche | Eigener Renderer, Shader, vier Looks, drei Qualitätsstufen, HUD, Kameras, Menüs | FPS-/Framezeit-Messung, Lesbarkeit, skalierbare Effekte |
| Audio | Eigene Musik und Geräusche, Motor- und Musikloops, Lautstärkeregelung | Dynamik, Mix, Übergänge und performante Wiedergabe verbessern |
| Daten | JSON-Spielstand, Cup-Erfolge, Bestzeiten und Zeitfahr-Geister | Robustheit, Schemaentwicklung und Kompatibilität |
| Plattformen | Windows 10/11 x64 (OpenGL 3.3) und macOS ab 11 (Apple Silicon/Intel), laut README | Bestehende Unterstützung verifizieren; Linux zunächst evaluieren |
| CI und Releases | GitHub Actions baut und testet Windows/macOS bei Push auf main oder manuell; ZIP-Artefakte, veröffentlichte Releases | Pull-Request-Prüfungen, versionierte Freigaben, Release-Checkliste |
| Lizenzen | Herkunftsnachweise für Audio und Schrift vorhanden; keine separate Projektlizenz im Repository gefunden | Rechte und Lizenzmodell gemeinsam klären, bevor Inhalte oder Pakete weiterverteilt werden |

### Technische Orientierung

| Datei/Verzeichnis | Verantwortung |
| --- | --- |
| `src/main.rs`, `src/app.rs` | Einstieg, Spielzustände, Eingabe, Menüs, Spielablauf und HUD |
| `src/sim.rs` | Physik, Rennlogik, KI, Ereignisse und Simulationstests |
| `src/track.rs`, `src/world.rs`, `src/craft.rs` | Strecken, Weltgeometrie, Gleiter und Inhaltsdefinitionen |
| `src/render.rs`, `src/shaders/` | OpenGL-Rendering und Effekte |
| `src/ui.rs` | Gemeinsame UI-Zeichenfunktionen |
| `src/audio.rs`, `studio/` | Audiowiedergabe, Mix und Audioerstellung |
| `src/save.rs` | Lokale Spielstände, Einstellungen und Rekorde |
| `.github/workflows/bauen.yml`, `paket/` | Automatisierte Builds und Paketierung |

### Befund zum HBI-Patch (separater Vorschlag)

Ein vorab erstellter Patch für genau v0.1.1 enthält unter anderem Änderungen an Splitscreen, Zeitmessung, Eingabe, Spielständen, HUD und Renderaufwand. Er ist **nicht im öffentlich geprüften main-Branch enthalten**.

Die separate Linux-Typprüfung und 15 Nicht-Audio-Tests des Patches waren erfolgreich; drei Audio-Tests wurden wegen fehlender Originalmedien nicht in den ausgewerteten Testlauf aufgenommen. Ein grafischer Live-Test, Hardware-Controller-Tests und native Windows-/macOS-Prüfungen stehen aus. Die Änderungen werden deshalb einzeln reviewed, getestet und bei Bedarf aufgeteilt, nicht pauschal als abgeschlossen gewertet.

## 3. Prioritäten und Meilensteine

| Priorität | Bedeutung |
| --- | --- |
| P0 – Blocker | Absturz, Datenverlust, unspielbarer Modus, fehlerhafter Release-Build oder gravierender Integritätsfehler |
| P1 – Kernziel | Für den aktuellen Meilenstein notwendig; muss vor Freigabe abgeschlossen oder begründet verschoben sein |
| P2 – Verbesserung | Sinnvoller Ausbau, kann bei Aufwand oder Regressionen verschoben werden |
| P3 – Option | Experiment oder langfristige Idee; keine Release-Verpflichtung |

Die Versionsziele sind **Vorschläge**, keine bereits beschlossenen Release-Tags. Patch-Versionen dienen vorrangig Korrekturen; Minor-Versionen markieren spielbare Funktionspakete. Jede Phase kann bei Bedarf mehrere Patch- oder Minor-Releases umfassen.

| Meilenstein | Zielversion (Vorschlag) | Fokus | Abhängigkeit | Status |
| --- | --- | --- | --- | --- |
| M1 – Fundament | v0.1.2 / weitere v0.1.x | Stabilität, Git-Workflow, CI, technische Baseline | v0.1.1 | Zur Abstimmung |
| M2 – Gameplay | v0.2.0 | Fahrgefühl, Eingabe, KI und Balancing | M1 | Geplant |
| M3 – Präsentation | v0.3.0–v0.4.x | Grafik, HUD, Audio, Zugänglichkeit | M2; einzelne Fixes früher möglich | Geplant |
| M4 – Expansion | v0.5.0–v0.7.x | Inhalte, Motivation, Werkzeuge | M2/M3 | Geplant |
| M5 – Multiplayer | v0.8.x, falls freigegeben | Mehrspieler-Ausbau | M1–M4; Netzwerk-Prototyp und Go/No-Go | Optionaler Ausbau |
| M6 – Release | v0.9.x → v1.0.0 | Beta, Qualität, Distribution | Freigegebener Funktionsumfang | Langfristig |

**Datumsplanung:** Erst nach gemeinsamer Aufwandsschätzung. Kein Meilenstein rechtfertigt instabile Zwischenstände oder künstliche Deadlines. M6 kann auch ohne Online-Multiplayer erreicht werden, wenn beide Entwickler dies entscheiden.

## 4. Phase 1 – Technisches Fundament

**Ziel:** Stabile, nachvollziehbare Zusammenarbeit und eine messbare Ausgangsbasis, möglichst ohne grundlegende Gameplay-Änderungen.

### Arbeitspakete

- [ ] **P0 | FND-01:** Bekannte Bugs reproduzieren und in Issues mit Version, Plattform, Schritten, Erwartung und tatsächlichem Ergebnis erfassen. Insbesondere Splitscreen mit identischem Gleitermodell, Framedrops, Rundenübertritte und fehlerhafte Spielstände prüfen.
- [ ] **P1 | FND-02:** HBI-Patch auf v0.1.1 reviewen und nach Themen aufteilen; jede Änderung separat prüfen, testen und nur nach Freigabe integrieren.
- [ ] **P1 | FND-03:** Repository-Workflow, Review-Regeln, Verantwortlichkeiten, Changelog und Versionspolitik vereinbaren.
- [ ] **P1 | FND-04:** Bestehenden Windows-/macOS-Workflow um Pull-Request-Prüfungen ergänzen; Cargo-Tests und Release-Builds (möglichst mit `--locked`) als Pflichtprüfungen etablieren. Veröffentlichungen weiterhin bewusst freigeben.
- [ ] **P1 | FND-05:** Dokumentation für Build-Voraussetzungen, Verzeichnisstruktur, Datenfluss und manuelle Smoke-Tests anlegen. Rust-Toolchain-Baseline definieren.
- [ ] **P1 | FND-06:** Baseline-Messung für CPU, GPU, RAM, Ladezeiten, FPS und Framezeiten; Testszene, Auflösung, Grafikprofil, Gerät, Treiber und Commit dokumentieren.
- [ ] **P1 | FND-07:** Regressionstests für Rennzeit und Runden, Startfeld, Spieler-/Controllerzuordnung, Speicherformat und Bestzeiten ergänzen. Spielstände aus der älteren Version testen.
- [ ] **P2 | FND-08:** Linux-Build mit passenden eframe-Backend-Features und Systembibliotheken evaluieren. Linux-Support erst ankündigen, wenn Build, Eingabe, Audio und ein vollständiger Spieltest funktionieren.
- [ ] **P1 | FND-09:** Code- und Asset-Lizenzmodell mit dem Projektinhaber klären, Herkunftsnachweise erhalten.

### Abschlusskriterien M1

- [ ] Beide Entwickler können aus einem frischen Checkout einen dokumentierten Build für ihre vereinbarten Plattformen erstellen.
- [ ] Windows-/macOS-Release-Builds und vollständige Cargo-Tests mit Original-Assets sind für den Release-Kandidaten erfolgreich; PR-Prüfungen sind aktiv.
- [ ] Cup, Einzelrennen, Zeitfahren, Abräumer und Duell wurden mindestens einmal manuell getestet; keine offenen P0-Blocker.
- [ ] Testfälle für bekannte Regressionen bestehen, insbesondere gleiches Gleitermodell im Duell, Rundenübertritt und Speichern/Laden.
- [ ] Baseline-Protokoll für mindestens ein Referenzsystem je tatsächlich getesteter Zielplattform liegt vor; fehlende Hardware wird ausgewiesen.
- [ ] Changelog, Versionsstand und offene P1-Restpunkte sind dokumentiert; Release-Freigabe erfolgt gemeinsam.

## 5. Phase 2 – Gameplay, Steuerung und Game Feel

**Ziel:** Gut kontrollierbare Geschwindigkeit, verständliche Mechaniken und faire Rennen, ohne die bestehende Identität zu verlieren.

- [ ] **P1 | GME-01:** Fahrgefühl zunächst mit aktuellen Gleitern auf repräsentativen Streckentypen bewerten; Lenkung, Luftbremse, Flug, Drift und Boost getrennt abstimmen.
- [ ] **P1 | GME-02:** Framerate-unabhängige Rennzeit und Eingabeverarbeitung sicherstellen; Kollisionsreaktionen, Ausfallwertung und Rundenlogik verifizieren.
- [ ] **P1 | GME-03:** Annahmen zu KI und Schwierigkeiten anhand reproduzierbarer Seeds, Zieleinläufe, Rundenzeiten und Ausfallquoten überprüfen.
- [ ] **P1 | GME-04:** Tastatur- und Gamepad-Belegung, Analogachsen, Deadzones, Controller-Hotplug und Splitscreen-Zuordnung verbessern; frei belegbare Kernaktionen vorsehen.
- [ ] **P2 | GME-05:** Trainings-/Tutorialmodus für grundlegende Fahrmechaniken, Energie und Kampfmechanik ergänzen.
- [ ] **P2 | GME-06:** Eigenschaften und Tuning der 30 vorhandenen Gleiter ausbalancieren; Änderungen dokumentieren und keine unbeabsichtigte dominante Gleiterwahl erzeugen.

### Abschlusskriterien M2

- [ ] Simulationszeit und Rennzeit bleiben bei reproduzierbaren Eingaben mit unterschiedlichen Render-Frameraten konsistent; absichtliches Stall-Limit wird dokumentiert.
- [ ] Auf allen 12 Strecken lassen sich KI-Mehrfachläufe mit einer einheitlichen Testmatrix durchführen; Ausfall-/Zieleinlaufquoten und Rundenzeiten sind je Schwierigkeitsgrad dokumentiert und vereinbarte Grenzwerte erfüllt.
- [ ] Alle fünf vorhandenen Modi sind auf den vereinbarten Geräten spielbar. Tastatur und Gamepad können die vorgesehenen Aktionen zuverlässig auslösen.
- [ ] Falls Neu-Belegung eingeführt wurde: Belegung, Rücksetzen, Konflikterkennung und Speicherung sind getestet.
- [ ] Mindestens zwei strukturierte Spieltests mit Feedback und Änderungsprotokoll; Trainingsumfang nach gemeinsamem Beschluss abgenommen.

## 6. Phase 3 – Grafik, Effekte, Audio und Benutzeroberfläche

**Ziel:** Eine erkennbare, eigenständige Präsentation mit glaubwürdigem Geschwindigkeitsgefühl und kontrolliertem Leistungsbedarf. Vorhandene Looks und Originalmusik sind Ausgangspunkt, kein automatischer Ersatzauftrag.

- [ ] **P1 | PRE-01:** Visuelle Leitlinien für Gleiter, Strecken, UI, Farbgebung, Licht und Typografie vereinbaren; vorhandene Looks evaluieren.
- [ ] **P1 | PRE-02:** Renderer profilieren und teure Schatten-, Mesh-, Partikel- und Postprocessing-Pfade gezielt optimieren; Qualitätseinstellungen nachvollziehbar gestalten.
- [ ] **P2 | PRE-03:** Triebwerks-, Boost-, Drift-, Kollisions- und Umwelteffekte ausbauen; reduzierte Bewegung, reduzierte Blitz- und Kameraschütteleffekte als konfigurierbare Optionen prüfen.
- [ ] **P1 | PRE-04:** HUD und Menüs für Runden-/Rennzeit, Platzierung, Energie, Drift, Rekorde und Splitscreen lesbar und konsistent gestalten.
- [ ] **P1 | PRE-05:** Vorhandene Musik und Geräusche auf Lautheit, Clipping, Loop-Übergänge, Verständlichkeit und Priorisierung prüfen. Musik-/Effektregler beibehalten.
- [ ] **P2 | PRE-06:** Zusätzliche eigene Musikstücke und Soundeffekte nach gemeinsamem Audiobriefing produzieren; Originalquellen, Stems und Lizenznachweise dokumentieren.

### Abschlusskriterien M3

- [ ] Vorher-/Nachher-Vergleich für ausgewählte Strecken und Gleiter sowie HUD in Einzel- und Zweispieleransicht liegt vor; keine kritischen Überlagerungen oder Informationsverluste.
- [ ] Auf derselben Referenzhardware unter denselben Bedingungen werden Median-FPS, 95. Perzentil der Framezeit, Ladezeit und RAM-Verbrauch mit M1 verglichen. Konkrete Budgets werden nach M1 vereinbart; nicht akzeptierte Regressionen werden behoben.
- [ ] Grafik- und Bewegungseinstellungen bleiben nach Neustart erhalten und beeinflussen den vorgesehenen Effekt.
- [ ] Original-Audio-Tests bestehen; zusätzliche Audioassets besitzen dokumentierte Herkunft. Keine hörbare digitale Übersteuerung oder fehlerhaften Loop-Übergänge im definierten Hörtest.
- [ ] Der gemeinsam vereinbarte Grafik- und Audiostil ist freigegeben.

## 7. Phase 4 – Spielumfang, Motivation und Werkzeuge

**Ziel:** Erweiterungen, die Wiederspielwert schaffen und nachhaltig wartbar sind. Bestehende Cups, Abräumer und Zeitfahr-Geister werden weiterentwickelt, nicht nochmals als neue Grundfunktionen implementiert.

- [ ] **P1 | CNT-01:** Strecken- und Gleiterschemata, Validierungsregeln sowie interne Content-Pipeline dokumentieren.
- [ ] **P2 | CNT-02:** Neue eigenständige Strecken/Gleiter, Umgebungen und Lackierungen prototypisieren. Umfang erst nach Aufwandsschätzung bestimmen.
- [ ] **P2 | CNT-03:** Cup-/Meisterschaftssystem, Statistiken und optional freischaltbare Inhalte erweitern. Grundlegende Modi bleiben zugänglich, sofern nicht anders beschlossen.
- [ ] **P2 | CNT-04:** Zusätzliche Varianten (z. B. Eliminierungs- oder Ausdauerrennen) entwerfen; Abgrenzung zum vorhandenen Abräumer-Modus klären.
- [ ] **P2 | CNT-05:** Zeitfahr-Geister und Rekordverwaltung ausbauen; Replay-Aufzeichnung als separates Konzept mit Datenformat und Versionskompatibilität evaluieren.
- [ ] **P3 | CNT-06:** Interne Streckeneditor-/Vorschauwerkzeuge als Prototyp. Ein öffentlicher Editor und Modding sind separate Entscheidungen.

### Abschlusskriterien M4

- [ ] Neue Inhalte lassen sich anhand einer dokumentierten Vorlage hinzufügen und durch automatisierte Validierung prüfen.
- [ ] Jeder freigegebene neue Inhalt beziehungsweise Modus besitzt ein vollständiges Start-/Renn-/Ergebnis-Szenario und mindestens einen Testfall.
- [ ] Alte 12 Strecken, 30 Gleiter und bestehende Modi bleiben erreichbar oder Änderungen wurden begründet und ausdrücklich abgesprochen.
- [ ] Fortschritt, Rekorde und gegebenenfalls Unlocks lassen sich speichern, wiederherstellen und von unterstützten älteren Spielständen migrieren.
- [ ] Nur beschlossene Inhalte zählen zum erforderlichen Meilenstein; optionale Werkzeuge erhalten eigene Issues.

## 8. Phase 5 – Multiplayer

**Ziel:** Bestehendes lokales Duell stabil halten, Mehrspielerfunktionen nur mit tragfähigem Konzept erweitern.

- [ ] **P1 | MUL-01:** Zweispieler-Splitscreen, gleiche Gleiterwahl, Fokuswechsel, Gamepad-Zuordnung und Ergebniswertung absichern (kritische Fixes bereits in M1).
- [ ] **P2 | MUL-02:** Für drei/vier lokale Spieler Machbarkeit, Kamera/HUD und Performance testen; nur bei akzeptabler Spielbarkeit umsetzen.
- [ ] **P2 | MUL-03:** Netzwerk-Prototyp für zwei Clients: authoritative Zustände oder geeignete Synchronisationsstrategie, Input-Latenz, Zustandsabgleich und Versionsprüfung.
- [ ] **P1 | MUL-04 (falls online freigegeben):** LAN/Online-Architektur, private Lobbys, Verbindungsabbrüche, Reconnect-Verhalten sowie Timeout- und Fehlermeldungen definieren.
- [ ] **P3 | MUL-05:** Online-Bestenlisten und Austausch von Geistern nur nach Entscheidung über Hosting, Datenintegrität, Datenschutz, Moderation und laufende Kosten.

### Abschlusskriterien M5

- [ ] Lokales Duell besteht die Geräte- und Mehrspieler-Testmatrix; beide Spieler bleiben bedienbar.
- [ ] Go/No-Go für Online-Modus ist dokumentiert, inklusive Aufwand, Hosting, Zuständigkeiten und messbarer Anforderungen an Latenz und Synchronität.
- [ ] Falls Go: Zwei unabhängige Clients können eine vollständige Runde und ein Rennen abschließen. Unter simuliertem Jitter, Latenz und Paketverlust werden definierte Fehlergrenzen eingehalten oder kontrollierte Fehler angezeigt.
- [ ] Falls Go: Abbruch, Versionskonflikt und Wiederverbindung wurden getestet. Eingehende Daten werden validiert; kein ungeprüfter Netzwerkzugriff auf lokale Spielstände.
- [ ] Bei No-Go bleibt Jetblade als lokaler Racer vollständig spielbar; der Release ist nicht blockiert.

## 9. Phase 6 – Beta, Release und Distribution

**Ziel:** Ein verlässlich installierbares, dokumentiertes und unterstützbares Spiel veröffentlichen.

- [ ] **P1 | REL-01:** Beta-Umfang einfrieren; verbleibende optionale Features in das Backlog verschieben.
- [ ] **P1 | REL-02:** Installationspakete, Systemvoraussetzungen, Versionsanzeige, Update-Hinweise und Fehlerbericht-Kanal konsolidieren; Windows-/macOS-Support absichern, Linux nur nach erfolgreicher Evaluierung.
- [ ] **P1 | REL-03:** Code- und Asset-Lizenzprüfung abschließen; Drittanbieter-Hinweise mit Paketen ausliefern.
- [ ] **P2 | REL-04:** Internationalisierung vorbereiten und vereinbarte Sprachen übersetzen; UI-Überläufe prüfen.
- [ ] **P1 | REL-05:** Öffentlichen oder geschlossenen Beta-Test planen, Feedback priorisieren, kritische Regressionen beheben und Kandidaten auf sauberen Systemen testen.
- [ ] **P2 | REL-06:** itch.io als mögliche Distribution bewerten; Steam erst nach gemeinsamer Entscheidung über Kosten, Store-Anforderungen und Pflegeaufwand.
- [ ] **P1 | REL-07:** Release-Notizen, Downloadpakete, Prüfsummen, Supportinformationen und Rückfallplan für problematische Releases vorbereiten.
- [ ] **P3 | REL-08:** Modding-Schnittstellen und weitere Distribution nach 1.0 separat bewerten.

### Abschlusskriterien M6

- [ ] Freigegebener Funktionsumfang vollständig dokumentiert; keine offenen P0- und keine ungeklärten verpflichtenden P1-Punkte.
- [ ] Alle automatisierten Tests und vereinbarten Plattform-Smoke-Tests erfolgreich, einschliesslich Installation/Start, aller freigegebenen Modi, Speicherung und Beenden.
- [ ] Release-Kandidat auf sauberen unterstützten Systemen installiert; bekannte Einschränkungen, Anforderungen und Supportkanal veröffentlicht.
- [ ] Lizenz-/Herkunftsnachweise vollständig im Paket; keine ungeklärten Rechte an veröffentlichten Inhalten.
- [ ] Version in Cargo.toml, Git-Tag, Release-Notizen und Paketbezeichnung konsistent; binäre Artefakte geprüft.
- [ ] Beide Entwickler geben den Release-Kandidaten ausdrücklich frei; der letzte stabile Download bleibt bei Bedarf verfügbar.

## 10. Gemeinsamer Entwicklungsworkflow

Vorschlag für ein kleines Team: kurze Feature-Branches statt eines dauerhaften zusätzlichen Entwicklungsbranches, sofern dieser keinen konkreten Nutzen bringt.

| Branch | Zweck |
| --- | --- |
| `main` | Stabiler, integrierter und grundsätzlich spielbarer Stand |
| `fix/<thema>` | Fehlerbehebung mit Reproduktion und Test |
| `feature/<thema>` | Abgegrenzte Funktion |
| `docs/<thema>` | Dokumentation und Projektplanung |
| `release/<version>` | Bei Bedarf kurzlebige Release-Stabilisierung |
| `develop` | Optional erst bei mehreren parallelen, längerfristigen Integrationen |

1. Issue mit Ziel, Priorität, betroffenen Modulen und Akzeptanzkriterien anlegen.
2. Eigenen Branch von aktuellem main abzweigen.
3. Kleine, logisch getrennte Commits erstellen; keine fremden oder unbeteiligten Änderungen.
4. Lokal prüfen und Pull Request mit Beschreibung, Testnachweisen und ggf. Screenshots öffnen.
5. Mindestens eine Freigabe durch den jeweils anderen Entwickler bei wesentlichen Änderungen; CI muss erfolgreich sein. Projektinhaber entscheidet über Release und Grundsatzfragen gemeinsam mit dem Mitentwickler.
6. In main integrieren, Changelog aktualisieren und Issue abschließen. Bei Regressionen gezielt korrigieren oder den betreffenden Commit revertieren; keine erzwungenen Pushes auf gemeinsame Branches.

Empfohlene Issue-Labels: `bug`, `feature`, `performance`, `gameplay`, `graphics`, `audio`, `multiplayer`, `documentation`, `platform:windows`, `platform:macos`, `platform:linux`, `priority:P0` bis `priority:P3`.

### Definition of Done

Eine Änderung gilt als fertig, wenn:

- [ ] das Issue und vereinbarte Akzeptanzkriterien erfüllt sind;
- [ ] eine reproduzierbare Prüfung oder ein automatisierter Regressionstest vorhanden ist;
- [ ] CI und die betroffenen manuellen Tests bestanden sind;
- [ ] kein ungeklärter Verlust an Spielständen, Inhalten oder Performance entsteht;
- [ ] Dokumentation, Changelog und ggf. Herkunftsnachweise angepasst sind;
- [ ] der Pull Request reviewed und integriert wurde.

## 11. Erste konkrete Arbeitsrunde

Zunächst ausschließlich Phase 1. Keine neue Engine, keine neue Render-API und kein Online-Multiplayer als Vorbedingung für die erste gemeinsame Version.

| Reihenfolge | Aufgabe | Ergebnis |
| --- | --- | --- |
| 1 | Roadmap und Branch-/Review-Regeln abstimmen | Gemeinsamer Entwicklungsrahmen |
| 2 | v0.1.1 unverändert als Baseline lokal starten und testen | Bugliste und Messprotokoll |
| 3 | HBI-Patch in überschaubare Teil-PRs zerlegen | Reviewbare Fixes für Startfeld, Zeitmessung, Eingabe, Persistenz und Anzeige |
| 4 | PR-CI und Regressionstests ergänzen | Automatischer Schutz gegen bekannte Fehler |
| 5 | Plattform- und Spielmodi-Smoke-Tests durchführen | Verifizierter Release-Kandidat |
| 6 | v0.1.x-Patchrelease gemeinsam freigeben | Erster gemeinsamer Stabilitätsmeilenstein |

### Noch gemeinsam zu entscheiden

- [ ] Welche Änderungen gehören tatsächlich in v0.1.2?
- [ ] Wer übernimmt Review, Testhardware, Build- und Release-Verantwortung?
- [ ] Welche Bildrate/Auflösung gelten auf welcher Referenzhardware als Mindestziel?
- [ ] Bleibt Windows/macOS der verbindliche Plattformumfang oder soll Linux hinzukommen?
- [ ] Welche Grafik- und Audioleitlinien sowie welches Lizenzmodell gelten?
- [ ] Welche zusätzlichen Modi, Netzwerkfunktionen oder Store-Ziele sind langfristig gewünscht?

## 12. Quellen der Bestandsaufnahme

Öffentlich eingesehener Stand vom 27.12.2026, ohne Schreibzugriff:

- [Repository-Metadaten (GitHub API)](https://api.github.com/repos/fl0wb0b/jetblade)
- [Commit v0.1.1 / main](https://github.com/fl0wb0b/jetblade/commit/99baae379a9ba34d51397dc19dd31584b88ca75f)
- [Releases](https://github.com/fl0wb0b/jetblade/releases) und [Tags](https://github.com/fl0wb0b/jetblade/tags)
- [README zum geprüften Commit](https://github.com/fl0wb0b/jetblade/blob/99baae379a9ba34d51397dc19dd31584b88ca75f/README.md)
- [Cargo.toml](https://github.com/fl0wb0b/jetblade/blob/99baae379a9ba34d51397dc19dd31584b88ca75f/Cargo.toml)
- [Quellcode-Module](https://github.com/fl0wb0b/jetblade/tree/99baae379a9ba34d51397dc19dd31584b88ca75f/src)
- [GitHub-Actions-Workflow](https://github.com/fl0wb0b/jetblade/blob/99baae379a9ba34d51397dc19dd31584b88ca75f/.github/workflows/bauen.yml)

Statusangaben zu Funktionen basieren auf Code, README und Release-Metadaten. Die Existenz des CI-Workflows wurde geprüft; der aktuelle Erfolg sämtlicher historischer Actions-Läufe und tatsächliche Performance auf Zielhardware wurden nicht verifiziert. Die Roadmap ist ein Planungsentwurf; die vorgeschlagenen Grenzwerte, Versionen, Rollen und optionalen Erweiterungen sind noch nicht verbindlich beschlossen.
