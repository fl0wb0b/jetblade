# Bekannte Einschränkungen · v0.2.0-rc.1

**Interner Kandidat.** Die Datei `BUILD.txt` im Spielordner unterscheidet den GNU-Prüfbau vom lokalen MSVC-Build. Der interne Test und eine spätere Freigabe sind getrennte Entscheidungen.

| Befund | Auswirkung und Umgang |
|---|---|
| **Gering · Hilfe im Duell** | Die Seite „Steuerung“ teilt sich eine Spalte für Solo und P1. Sie nennt auch im Duell Pfeile und Umschalt. Tatsächlich gehören die Pfeile P2. P1 nutzt WASD und senkt die Nase mit X. Die Eingabelogik und der Hilfetext stehen in getrennten Tabellen in `src/app.rs`. Die [README](../../README.md) zeigt die tatsächliche Belegung. Keine Codeänderung im Freeze. |
| **Gering · Abweichende Modusnamen** | In der Rennpräsentation verwendet das Banner in `src/app/staging.rs` „Zeitrennen“ und „Ausschalten“. Gemeint sind „Zeitfahren“ und „Abräumer“ aus dem Hauptmenü. Ursache sind separate Beschriftungstabellen. Kein Einfluss auf die Regeln. |
| **Bauart** | Der zusätzliche GNU-Crossbuild wurde unter Linux erzeugt. Die Windows-spezifische Symbol- und Dateiversionsressource ist an den Windows-Buildhost gebunden. Beim GNU-Prüfbau können diese Explorer-Angaben fehlen. Maßgeblich sind `BUILD.txt` und die Anzeige im Spiel. |
| **Windows-Abnahme offen** | Echte GPU, Treiber, OpenGL, DPI, Alt+Tab, Vollbild, Ton, Controller und Hotplug sind am Zielgerät zu prüfen. Die automatischen Paketaufnahmen deaktivieren Audio und Pads. |
| **Start und Speicher** | Erster Weltaufbau und Grafiktreiber können das erste Bild verzögern. Software-Rendering erlaubt keine belastbare Aussage über native Bildrate, langfristige Speicherbelegung oder dedizierten VRAM. |
| **Gemeinsamer Spielstand** | Der portable Programmordner enthält keinen eigenen Fortschritt. Unterschiedliche Builds unter demselben Konto verwenden dieselbe Datei. Vor dem Vergleich bei beendetem Spiel sichern oder ein Testkonto nutzen. Alte Ghost-Zeiten ohne exakten Wert sind Näherungen. |
| **Weitere Systeme** | macOS Intel und ARM sind typgeprüft, ohne Apple-SDK-Link oder Start. Linux nutzt eine getrennte X11-Prüfkonfiguration. Beide Portierungen und Abnahmen bleiben bei Fl0wb0b. |
| **Vor öffentlicher Weitergabe klären** | Eine Projektlizenz und vollständige Nachweise für die Verwendung der Projektgrafiken fehlen. Die [Lizenzübersicht](LIZENZEN.md) enthält die offenen Entscheidungen. |

Bei Datenverlust, falscher Cup-Wertung, wiederholbarem Startabbruch oder Eingriff der Demo in echte Daten die Abnahme unterbrechen, Belege sichern und beide Prüfer informieren.
