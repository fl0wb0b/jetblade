# Bekannte Einschränkungen · v0.2.0

Stand 28. Dezember 2026.

| Befund | Auswirkung und Umgang |
|---|---|
| **Gering · Hilfe im Duell** | Die Seite „Steuerung“ teilt sich eine Spalte für Solo und P1. Sie nennt auch im Duell Pfeile und Umschalt. Tatsächlich gehören die Pfeile P2. P1 nutzt WASD und senkt die Nase mit X. Die Eingabelogik und der Hilfetext stehen in getrennten Tabellen in `src/app.rs`. Die [README](../../README.md) zeigt die tatsächliche Belegung. Keine Codeänderung im Freeze. |
| **Gering · Abweichende Modusnamen** | In der Rennpräsentation verwendet das Banner in `src/app/staging.rs` „Zeitrennen“ und „Ausschalten“. Gemeint sind „Zeitfahren“ und „Abräumer“ aus dem Hauptmenü. Ursache sind separate Beschriftungstabellen. Kein Einfluss auf die Regeln. |
| **Abnahme auf echten Geräten offen** | Echte GPU, Treiber, OpenGL, DPI, Alt+Tab, Vollbild, Ton, Controller und Hotplug sind am Zielgerät zu prüfen. Die automatischen Paketaufnahmen deaktivieren Audio und Pads. |
| **Start und Speicher** | Erster Weltaufbau und Grafiktreiber können das erste Bild verzögern. Software-Rendering erlaubt keine belastbare Aussage über native Bildrate, langfristige Speicherbelegung oder dedizierten VRAM. |
| **Gemeinsamer Spielstand** | Der portable Programmordner enthält keinen eigenen Fortschritt. Unterschiedliche Builds unter demselben Konto verwenden dieselbe Datei. Vor dem Vergleich bei beendetem Spiel sichern oder ein Testkonto nutzen. Alte Ghost-Zeiten ohne exakten Wert sind Näherungen. |
| **macOS und Linux** | Beide Pakete werden automatisch gebaut und getestet, aber noch nicht auf echten Geräten abgenommen. Die Mac-App ist nicht notarisiert. |
| **Mehrspieler** | Getestet mit nachgebildeter Leitung und auf einem Rechner, noch nicht zwischen zwei echten Anschlüssen. Der Host braucht übers Internet eine UDP-Freigabe für Port 47800. Die Verbindung ist nicht verschlüsselt. |
| **Lizenz** | Für Code und Projektgrafiken ist keine eigene Projektlizenz ausgewiesen. Siehe [Lizenzübersicht](LIZENZEN.md). |

Probleme bitte als [Fehlerbericht](FEHLERMELDUNG.md) festhalten.
