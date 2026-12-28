# Lizenzen und Ressourcen · Interner Prüfstand

**Jetblade v0.2.0-rc.1 · Prüfung am 28.12.2026 · Fl0wb0b & HWK**

Die ursprüngliche Projektbeschreibung und die Git-Historie weisen Fl0wb0b als ursprünglichen Entwickler aus. Der erste Commit ist `54e1223`. Die Historie mit den dort ausgewiesenen Autoren und Co-Autoren bleibt erhalten. Der geprüfte Spielstand im Git-Verlauf endet bei `ce80f71bcef962fa07be1a4f681f8f8ec321da26`.

**Entscheidung vor öffentlicher Verteilung erforderlich.** Im Projektstamm fehlt eine allgemeine Lizenzdatei. Das Paket `jetblade` deklariert weder `license` noch `license-file`. Die Hinweise zu Schriften, Instrumenten und Bibliotheken gelten jeweils für diese Bestandteile. Sie legen keine Lizenz für Jetblade fest. Für eine Veröffentlichung müssen die Verantwortlichen die Rechte an Code und Assets bestätigen und den zulässigen Umfang der Weitergabe festlegen. Diese Bestandsaufnahme fügt keine Lizenz hinzu.

## Herkunft und Auslieferung

| Bestandteil | Nachweis und Verwendung | Prüfstatus |
|---|---|---|
| Code und Build | Git-Verlauf ab `54e1223`, Rust, OpenGL/egui. Der interne RC enthält dieselbe Spielimplementierung wie `ce80f71`. | Projektlizenz und Umfang der Beitragsrechte offen. |
| Modelle und Strecken | `src/craft.rs`, `src/track.rs`, `src/world.rs`. Geometrie entsteht im Programm. 30 Gleiter, zwölf feste Kurse, Zufallsgenerator. Der ursprüngliche README-Text beschreibt Gleiter und Strecken als Eigenentwicklungen. | Keine separate Freigabe zur Weiterverwendung der Modelle, Namen und Strecken ausgewiesen. |
| Grafik | 16 Texturen, sieben Himmel, zwölf Kursbilder. Die ursprüngliche README beschreibt Texturen und Himmel als KI-gemalt. Kursbilder stammen im Projekt aus JB-006. Die sechs README-Bilder wurden aus diesem RC gerendert. | Modell-, Quellen- und Nutzungsnachweise für die ursprünglichen Grafikdateien im Checkout nicht vollständig. Nutzungsumfang und Screenshot-Verwendung klären. |
| Piloten | `e5a4dd7` enthält genau `Pilot_01.png` bis `Pilot_30.png`. `pilots.rs` liest die nummerierten Bilder und erstellt pro Pilot zwei JPEGs mit 512 und 128 Pixeln Kantenlänge. Die Original-PNGs gehören nicht ins Windows-Paket. | Freigabe der Bildquellen und Figuren für öffentliche Verteilung dokumentieren. Das reguläre Bild Nr. 30 bleibt enthalten. Die reservierte Final-Omen-Variante ist ausgeschlossen. |
| Marke und App-Symbol | Wortmarke, kompakte Version und Flügel als SVG und PNG in `assets/brand` aus `0952195`. Der Renderer bettet die beiden Wortmarken ein. Die kompakte Grafik liegt zusätzlich für die README bei. Der native Windows-Build nutzt `paket/symbol.ico`. | Keine eigenständige Lizenz oder Markenprüfung belegt. Nutzung von Logo, Symbol und Namen bestätigen. |
| Saira | Medium, Bold, Black. Copyright 2016 The Saira Project Authors (omnibus.type@gmail.com), Reserved Font Name „Saira“. Unveränderte Einbettung. | [SIL Open Font License 1.1 mit Originalvermerk](../../assets/fonts/OFL.txt) liegt bei. |
| Musik und Effekte | Acht Musikstücke, 26 weitere OGG-Dateien und Schleifenmarken sind in `src/audio.rs` eingebunden. Laut Originalnachweis wurden Kompositionen und Klanggestaltung für dieses Spiel mit dem Studio-Werkzeug erstellt. | Keine Einzeldateien, Rohaufnahmen oder Studio-Werkzeuge im Spielpaket. Projektverantwortliche bestätigen vor Veröffentlichung die Rechte an den fertigen Mischungen. |
| Schlagzeug | MuldjordKit von Lars Muldjord / DrumGizmo, SFZ-Fassung von kinwie. Gemischt, gefiltert, verdichtet und verlangsamt. [Quellenangabe](https://github.com/sfzinstruments/DrumGizmo.MuldjordKit) und [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). | Die Attribution samt Bearbeitungen bleibt in [HERKUNFT.txt](../../assets/sound/HERKUNFT.txt). Die Kurzangabe im Spiel wurde erhalten. |
| Gitarren und Bass | Karoryfer Samples, Black And Green Guitars sowie Black And Blue Basses. Laut [Originalnachweis](../../assets/sound/HERKUNFT.txt) unter [CC0](https://creativecommons.org/publicdomain/zero/1.0/). | Ursprüngliche Links und Hinweise unverändert. |
| Weitere Fonts und Eingabedaten | `epaint_default_fonts` enthält unter anderem Hack, Ubuntu und Emoji-/Icon-Schriften. Die aktivierten Features bestimmen die Einbettung. GilRs enthält die SDL-Controllerdatenbank. | Erfasste Font-Lizenzen, Urhebertexte und `SDL_GameControllerDB/LICENSE` stehen in [DRITTANBIETER.txt](DRITTANBIETER.txt). |

## Cargo und Laufzeit

Das Haupt-Lockfile enthält neben Jetblade 273 externe Paketversionen. Die SHA-256-Werte der 273 abgerufenen Crate-Archive stimmen mit dem Lockfile überein. Das vollständige Inventar im Quellpaket liegt unter `docs/release/CARGO-INVENTAR.md`. Die getrennte Audio-Werkstatt `studio` ist kein Bestandteil dieses Builds.

| Direkt im Hauptmanifest | Festgestellte Funktion |
|---|---|
| cpal, lewton | Audioausgabe und Vorbis-Dekodierung |
| eframe, glam, image | Fenster, UI, OpenGL, Vektoren und Bilddekodierung. image bereitet auch Porträts beim Build auf. |
| gilrs | Controller |
| serde, serde_json | Einstellungen und Spielstand |
| winresource | Windows-Buildwerkzeug für Symbol und Dateiinformationen |
| winit | Zusätzlicher direkter Eintrag für macOS, außerdem transitiv über eframe |

Die beiden Abfragen `cargo metadata --locked --format-version 1 --filter-platform` für Windows x64 GNU und MSVC ergeben zusammen 146 externe Paketversionen. Das umfasst auch optionale Komponenten und Werkzeuge. [DRITTANBIETER.txt](DRITTANBIETER.txt) ordnet die Lizenzkennungen, Quellen und Fundstellen den Texten zu. Bei Crates ohne eigene Textdatei, die Apache-2.0 zulassen, ist der Standardtext mit Quellverweis und vorhandenen Urheberangaben aufgeführt. Für self_cell wurde die Apache-2.0-Option berücksichtigt. Die Windows-Liste ist ein konservatives Inventar und keine Aussage, dass alle Einträge im Binärcode vorkommen.

Die Distribution enthält zusätzlich die Hinweise der verwendeten Rust-Standardbibliothek in `docs/release/COPYRIGHT-library.html`. Der separate GNU-Prüfbau enthält außerdem die Debian-Hinweise zu MinGW-w64 und GCC. Das MSVC-Ziel fordert statische CRT-Einbindung. Es werden keine fremden DLLs beigelegt. Projektfremde zusätzliche Importe stoppen den Paketbau zur manuellen Prüfung. Systembibliotheken und Grafiktreiber stammen aus der Zielumgebung. Die Analyse direkter PE-Importe allein deckt dynamisch geladene Komponenten und die Funktion der Treiber nicht ab.

## Vor öffentlicher Weitergabe

- [ ] Projektleitung bestätigt die Verteilungsrechte für den Code und die Beiträge und legt den vorgesehenen Lizenzumfang fest.
- [ ] Nachweise für Piloten, Marke, Symbol, KI-Grafiken, Kursbilder, Screenshots sowie die fertigen Tonmischungen liegen vor.
- [ ] Den finalen nativen Abhängigkeitsbaum, die Hinweise der tatsächlichen Toolchain und alle mitgelieferten Dritttexte gegen das endgültige ZIP abgleichen. Zusätzliche DLLs erst nach dokumentierter Prüfung einbeziehen.
- [ ] Ursprüngliche Urheberangaben und unveränderte Herkunfts- und Lizenztexte im Archiv prüfen. Interne Unterlagen und reservierte Inhalte aus einer späteren öffentlichen Fassung ausschließen.

Zur Einordnung dienen die Originaldateien im Checkout und die Erläuterungen zu [Repository-Lizenzen](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository), [SIL OFL](https://openfontlicense.org/open-font-license-official-text/) und [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0). Die Prüfung ersetzt keine ausdrückliche Rechtefreigabe.
