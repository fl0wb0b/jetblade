# Bekannte Einschränkungen · v0.3.0

Stand 29. Dezember 2026.

| Befund | Auswirkung und Umgang |
|---|---|
| **Bildrate mit neuer Grafik** | Karten, Schatten und Effekte brauchen mehr Leistung als 0.2.0. Auf einer RTX 3060 unter Windows lief es in zwei Cup-Rennen flüssig, schwächere Grafikkarten, Mac und Linux sind nicht gemessen. Ruckelt es, in den Optionen die Grafikstufe senken: Die niedrigste lässt Fernschatten, Abdunklung und Sonnenstrahlen weg. |
| **Looks Plakat, Beton und Glas** | Neues Licht und Effekte wurden vor allem im Look „Klar“ geprüft. |
| **Alte Bestzeiten** | Rekorde und Geister aus 0.2.0 bleiben erhalten. Das Höchsttempo des Tuning-Reglers ist etwas niedriger, Bestzeiten mit vollem Höchsttempo sind dadurch schwerer zu schlagen. |
| **Bestwert im Abräumer** | Der neue Abräumer zählt getrennt. Der alte Bestwert aus 150 Sekunden bleibt gespeichert und steht bei den Bestzeiten daneben. |
| **Balance von Angriffen und Abräumer** | Schaden der Luftbremse und Zeitgutschriften sind nur in der Simulation gemessen, nicht mit Spielern. |
| **Gering · Hilfe im Duell** | Die Seite „Steuerung“ teilt sich eine Spalte für Solo und P1. Sie nennt auch im Duell Pfeile und Umschalt. Tatsächlich gehören die Pfeile P2. P1 nutzt WASD und senkt die Nase mit X. Die Eingabelogik und der Hilfetext stehen in getrennten Tabellen in `src/app.rs`. Die [README](../../README.md) zeigt die tatsächliche Belegung. Keine Codeänderung im Freeze. |
| **Gering · Abweichende Modusnamen** | In der Rennpräsentation verwendet das Banner in `src/app/staging.rs` „Zeitrennen“. Gemeint ist „Zeitfahren“ aus dem Hauptmenü. Ursache sind separate Beschriftungstabellen. Kein Einfluss auf die Regeln. |
| **Abnahme auf echten Geräten offen** | Echte GPU, Treiber, OpenGL, DPI, Alt+Tab, Vollbild, Ton, Controller und Hotplug sind am Zielgerät zu prüfen. Die automatischen Paketaufnahmen deaktivieren Audio und Pads. |
| **Start und Speicher** | Erster Weltaufbau und Grafiktreiber können das erste Bild verzögern. Software-Rendering erlaubt keine belastbare Aussage über native Bildrate, langfristige Speicherbelegung oder dedizierten VRAM. |
| **Gemeinsamer Spielstand** | Der portable Programmordner enthält keinen eigenen Fortschritt. Unterschiedliche Builds unter demselben Konto verwenden dieselbe Datei. Vor dem Vergleich bei beendetem Spiel sichern oder ein Testkonto nutzen. Alte Ghost-Zeiten ohne exakten Wert sind Näherungen. |
| **macOS und Linux** | Beide Pakete werden automatisch gebaut und getestet, aber noch nicht auf echten Geräten abgenommen. Die Mac-App ist nicht notarisiert. |
| **Mehrspieler** | Getestet mit nachgebildeter Leitung und auf einem Rechner, noch nicht zwischen zwei echten Anschlüssen. Der Host braucht übers Internet eine UDP-Freigabe für Port 47800. Die Verbindung ist nicht verschlüsselt. |
| **Lizenz** | Für Code und Projektgrafiken ist keine eigene Projektlizenz ausgewiesen. Siehe [Lizenzübersicht](LIZENZEN.md). |

Probleme bitte als [Fehlerbericht](FEHLERMELDUNG.md) festhalten.
