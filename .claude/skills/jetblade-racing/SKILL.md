---
name: jetblade-racing
description: Use when changing or judging how Jetblade races - Fahrgefühl, Lenkung, Drift, Boost, Energie, Gewicht, Tuning, Gleiter-Balance, KI-Gegner, Schwierigkeitsstufen, Windschatten, Rempler or Strecken in src/sim.rs, src/craft.rs or src/track.rs. Also when someone says a Gleiter is too strong or too weak, a race is unfair or boring, or asks for a new track.
---

# Rennspiel-Design für Jetblade

Werte im Fahrmodell sind billig zu ändern und schwer zu beurteilen. Deshalb: Ziel nennen, vorher messen, einen Wert ändern, gleich noch einmal messen, abhängige Stellen nachziehen.

## Ablauf

1. **Ziel in einem Satz:** Was soll der Spieler spüren, und an welcher Zahl erkennt man es?
2. **Vorher messen** mit `balance_messen.rs` aus diesem Ordner (siehe unten). Ausgabe aufheben.
3. **Einen Wert ändern.** Passende Stelle aus der Tabelle wählen.
4. **Abhängige Stellen** aus der Liste unten nachziehen.
5. **Ganze Testsuite**, bevor die lange Messung läuft. Rot heißt: erst klären, siehe „Rote Tests“.
6. **Nachher messen**, gleiche Vorlage, gleiche Auswahl. Danach einmal mit mehr `WDH`, damit der Wert nicht nur auf den Startwerten gut aussieht, auf denen er gewählt wurde.
7. **Bericht** nach der Vorlage am Ende.

## Wo die Regler liegen

| Wirkung | Stelle in `src/sim.rs` | Wer spürt es |
|---|---|---|
| Höchsttempo, Beschleunigung, Tuning, Gewicht | `Craft::drive` in `src/craft.rs` | alle |
| Lenkträgheit nach Gewicht | `resp` | nur Menschen, KI hat fest 14 |
| Kurvenradius nach Tempo | `turn_rate` | alle, die KI plant auch damit |
| Haftung, Drift, Driftschub | `grip`, `drift`, `kick_t` | alle |
| Boost: Kosten, Dauer, Schub | `BOOST_COST`, `boost_t`, `kick` | alle, erst ab Runde zwei |
| Schaden an der Bande | `// --- Rand`, `dmg` mit `armor` | Menschen voll, KI ein Fünftel |
| Schaden durch Rempler und Angriffe | `hurt` in `collide` | eigene Faktoren je nach Mensch oder KI und Stufe |
| KI-Tempo je Stufe | `base` + `0.045 * skill` | nur KI |
| Gummiband | `gap / 9000`, −5 bis +4,5 % | nur KI, nicht im Zeitfahren |
| KI-Fahrweise: Spurwahl, Lenkung, Boost | `think`, Bausteine in `src/sim/ai.rs` | KI und Autopilot |
| KI-Fehler und Tagesform | `slip_up` und `form` in `src/sim/ai.rs`, Wirkung aufs Tempo in `drive` | nur KI |
| Werte je Gleiter | Tabelle `CRAFTS` in `src/craft.rs` | alle |

Betrifft es einen Gleiter, dessen Zeile in `CRAFTS` ändern. Betrifft es eine ganze Klasse, die Formel.

## Messen

`balance_messen.rs` in `mod tests` von `src/sim.rs` einfügen, dann:

```bash
cargo test --release --locked balance_messen -- --ignored --nocapture
```

**SOLO** zeigt reines Tempo auf allen zwölf Strecken bei Tuning 0, 0.5 und 1. **FELD** zeigt Platz, Ankunft und Energieverlust als Mensch unter 29 gleich starken KI-Gegnern. Der Überblick über alle 30 dauert mit vier Kernen rund eine halbe Minute, streut im FELD aber stark. Für eine Entscheidung wenige Gleiter genau messen, betroffene und bisher stärkste:

```bash
GLEITER=2,8,20,9,21 STUFEN=0,1,2 WDH=3 cargo test --release --locked balance_messen -- --ignored --nocapture
```

| Falle | Warum die Zahl täuscht |
|---|---|
| Gleiter in `full_field_finishes_every_track` vergleichen | Dort steigt `skill` mit der Gleiternummer und der Startplatz auch. Der Test prüft nur, ob das Feld ankommt. |
| Reine KI-Rennen (`human: None`) | Lenkträgheit und voller Bandenschaden fehlen, schwere und gepanzerte Gleiter wirken falsch. `human: Some(0)` mit `auto = true` nehmen. |
| Nur Solozeit | Panzerung und Gewicht zahlen sich erst im Feld aus. |
| Tuning nur mit fehlerfreiem Autopiloten vergleichen | Er verliert kaum Tempo, Beschleunigung wirkt wertlos. `tuning_is_a_real_choice` misst auch mit Tempoverlusten. |
| Kleine Unterschiede im FELD | Nur glauben, wenn sie deutlich größer sind als die beiden Standardfehler (`±`) zusammen. Sonst `WDH` erhöhen. |
| Platz ohne Ankunft lesen | Ein Ausfall zählt als hinterer Platz. Platz und „im Ziel“ immer zusammen nennen. |

Der Autopilot bremst kaum und driftet selten. Zahlen belegen Tempo und Fairness, nie Fahrspaß.

## Abhängige Stellen

- **Antriebsformel** steht nur in `Craft::drive`, Rennen, Datenblatt und HUD lesen sie dort. Die Sollwerte in `src/app/hangar/tests.rs` (`all_tunes_match_…`, `grades_and_extremes`) sind absichtlich getrennt und müssen mitgeändert werden.
- **Rekorde und Geister** liegen je Streckenname im Spielstand. Ändert sich Tempo oder Strecke, sind alte Bestzeiten nicht mehr vergleichbar. Nichts löschen, sondern im Bericht als Entscheidung für Fl0wb0b und HWK nennen.
- **Strecke geändert:** Vorschaubild `assets/courses/NN.jpg` passt nicht mehr. Texte in `src/app/course/data.rs` prüfen.
- **`CHANGELOG.md`** ergänzen.

## Rote Tests nach einer Fahrwertänderung

`player_survives` und `hulls_stay_above_deck` fahren mit festem Startwert. Jede Tempoänderung verschiebt alle Rennen und kann sie kippen, auch wenn nichts schlechter wurde. Schon der Stand 0.2.0 fällt mit vielen anderen Startwerten durch.

1. Alten und neuen Stand mit denselben zehn oder mehr Startwerten laufen lassen und die Ausfälle vergleichen.
2. Neuer Stand schlechter: Wert zurücknehmen oder anpassen.
3. Kein Unterschied: Zahlen in den Bericht und die Entscheidung Fl0wb0b und HWK vorlegen. Grenzen und Startwerte nicht selbst ändern, die Änderung gilt bis dahin als nicht mergefertig.

## Strecken

`TRACKS` in `src/track.rs`: `G(Länge, Höhe)`, `R`/`L(Grad, Radius, Höhe)`, dazu `feats` mit Ort in Bausteinen (`3.5` = Mitte des vierten).

- Harte Grenzen aus `tracks_are_drivable`: engster Radius ab 120 m, Länge 5.000 bis 10.500 m, Abstand zwischen Streckenteilen ab 34 m.
- Bei rund 260 m/s sind 100 m etwa 0,4 s. Kurven, Lücken und Inseln müssen vorher sichtbar sein.
- Jede Strecke braucht ein eigenes Merkmal, Wechsel aus schnell und technisch, und mindestens eine Wahl zwischen sicher und schnell. Muster dafür: `Split` mit `Charge` auf einer und `Boost` auf der anderen Seite.
- `Charge` so verteilen, dass Boosten ab Runde zwei eine Entscheidung bleibt.
- Leichter Cup: breit, weite Radien, durchgehend Banden. Schwerer Cup: `NoRail`, `Gap`, enge Radien.
- `cargo test --release --locked draw_plan` schreibt den Plan aller Kurse als `jetblade_plan.png` ins Temp-Verzeichnis. Ansehen, dazu ein Prüfbild `rennen:<Strecke>:<Sekunde>`.

## Bericht

```
Ziel:        was der Spieler spüren soll
Änderung:    Datei, Wert alt → neu
Messung:     Vorlage, Strecken, Seeds; vorher → nachher für betroffene und stärkste Gleiter
Nachgezogen: abhängige Stellen
Offen:       Fahrtest durch Menschen, Rekorde und Geister, Unsicherheiten
```

„Fühlt sich besser an“ darf nur ein Mensch nach einer Fahrt sagen.
