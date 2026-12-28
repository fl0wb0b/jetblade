# Jetblade versionieren

`Cargo.toml` ist die Quelle der Paketversion. Sie steht dort ohne führendes `v`. Titelbildschirm und Hauptmenü verwenden `CARGO_PKG_VERSION` und stellen ein `v` voran. Die optimierte Cargo-Bauart `--release` entscheidet über die Optimierung, die Paketversion über die Entwicklungskennzeichnung.

## Schema

- **MAJOR** kennzeichnet grundlegende Entwicklungsstufen und ab 1.0 größere inkompatible Änderungen.
- **MINOR** bündelt größere Funktionen. Vor 1.0 können mehrere Arbeitspakete gemeinsam in einem solchen Release erscheinen.
- **PATCH** steht für Fehlerbehebungen und kleinere Verbesserungen.

| Beispiel | Bedeutung |
|---|---|
| `0.2.0-dev` | Laufende Entwicklung |
| `0.2.0-alpha.1` | Erster früher Teststand |
| `0.2.0-beta.1` | Erster breiterer Teststand |
| `0.2.0-rc.1` | Erster Freigabekandidat |
| `0.2.0` | Stabile Ausgabe |

Weitere Builds derselben Teststufe zählen den letzten Zahlenblock hoch. `-dev` bezeichnet den Arbeitsstand des Projekts. Für die zeitliche Reihenfolge von Vorabständen ist die Git-Historie verlässlich, die alphabetische Sortierung der Kennzeichnungen weicht davon ab.

## Stand wechseln und prüfen

1. Nur `[package].version` in `Cargo.toml` ändern. Die zugehörige Version des lokalen Pakets in `Cargo.lock` nachführen, etwa mit `cargo check --offline` bei vollständigem Cache. Für Linux eine separate Prüfkopie mit eframe/x11 und eigenem Prüf-Lockfile verwenden. Das Produktionsmanifest bleibt unverändert.
2. `git diff -- Cargo.toml Cargo.lock` prüfen. Bei einem reinen Versionswechsel bleiben alle Abhängigkeiten gleich.
3. `cargo check --locked` und `cargo test --release --locked` ausführen. Auf dem Titelbildschirm und im Hauptmenü unten rechts den Stand prüfen.

Bei einer Vorabversion ergänzt `build.rs` die ersten sieben Stellen von Git-HEAD, zum Beispiel `v0.2.0-dev · cc8ea7f`. HEAD und die aktuelle Branch-Referenz werden als Build-Eingaben überwacht. Bei abgetrenntem HEAD genügt die HEAD-Datei. Der Zusatz bezeichnet den letzten Commit. Lokale Änderungen am Arbeitsbaum werden nicht markiert.

Ohne Git, bei einem Quellarchiv oder bei einer stabilen Version erscheint nur die Version. Im Spiel ist kein Git erforderlich. Die macOS-Bundle-Felder verwenden den numerischen Teil, die vollständige Version bleibt im Menü erhalten. Ein Versionswechsel erstellt weder einen Git-Tag noch eine Veröffentlichung.

## Interner Stand v0.2.0-rc.1

`src/app/arcade/paint.rs` verwendet dieselbe Konstante für beide Ansichten. Der lokale RC-Index auf dem Ausgangscommit zeigt `v0.2.0-rc.1 · ce80f71`. Das Release-Skript hält zusätzlich den vollständigen Git-Tree fest. Nach einem genehmigten Commit würde der Kurzbezeichner dessen HEAD entsprechen. Das separate Werkzeug unter `studio/` hat seine eigene Version.

Der Windows-Build verwendet die Versionszeichenketten aus Cargo über winresource. Numerische Versionsfelder enthalten nur den numerischen Teil. Der unter Linux ausgeführte GNU-Crossbuild durchläuft den Windows-Hostteil von `build.rs` nicht.
