    // Messvorlage für die Gleiter-Balance. In `mod tests` von src/sim.rs einfügen, dann:
    //   cargo test --release --locked balance_messen -- --ignored --nocapture
    // Auswahl über Umgebungsvariablen, Vorgaben in Klammern:
    //   GLEITER=2,8,20   Nummern wie in CRAFTS, 1 bis 30 (alle)
    //   STUFEN=0,1,2     KI-Stufen (1)
    //   WDH=3            Wiederholungen je Strecke mit anderem Seed und Startplatz (1)
    // Nach der Messung wieder entfernen.
    //
    // SOLO: der Gleiter allein als Mensch, vom Autopiloten gelenkt. Zeigt reines Tempo.
    // FELD: derselbe Gleiter als Mensch gegen 29 KI-Gleiter mit gleichem Können und Tuning.
    // `human: Some(0)` mit `auto = true` ist Absicht: nur so gelten Lenkträgheit und voller
    // Bandenschaden des Spielers. Reine KI-Rennen blenden beides aus.
    #[test]
    #[ignore = "Messung, kein Regressionstest"]
    fn balance_messen() {
        let liste = |k: &str, d: Vec<usize>| std::env::var(k).map_or(d, |v| v.split(',').map(|x| x.trim().parse().unwrap()).collect());
        let wer: Vec<usize> = liste("GLEITER", (1..=30).collect()).into_iter().map(|n| n - 1).collect();
        let stufen = liste("STUFEN", vec![1]);
        let wdh = liste("WDH", vec![1])[0];
        let fahren = |r: &mut Race, k: usize| {
            r.time = 0.0;
            while r.time < 240.0 && r.ships[k].active() && r.ships[k].finish.is_none() {
                r.step(&[Input::default(); 2], true);
                r.events.clear();
            }
        };
        // Alle 30 fahren solo, damit der Streckenmedian bei jeder Auswahl gleich bleibt.
        let solo = each_track(|i| {
            let tr = Arc::new(track::track(i));
            (0..30).map(|craft| [0.0, 0.5, 1.0].map(|tune| {
                let mut r = Race::new(tr.clone(), Mode::Time, 3, 1, &[Entry { craft, human: Some(0), tune, skill: 0.6 }], 9);
                fahren(&mut r, 0);
                r.ships[0].finish.unwrap_or(f32::NAN)
            })).collect::<Vec<_>>()
        });
        // je Rennen: Gleiter, Platz, im Ziel, Energieverlust an der Bande, durch Gegner
        let feld = each_track(|i| {
            let tr = Arc::new(track::track(i));
            let mut out = vec![];
            for &craft in &wer {
                for &stufe in &stufen {
                    for w in 0..wdh {
                        let platz = [3, 15, 27][(i + w + stufe) % 3];
                        let mut grid: Vec<Entry> = (0..30).filter(|&c| c != craft).map(|c| Entry { craft: c, human: None, tune: 0.5, skill: 0.6 }).collect();
                        grid.rotate_left((w * 11 + i * 5 + stufe) % 29);
                        grid.insert(platz, Entry { craft, human: Some(0), tune: 0.5, skill: 0.6 });
                        let mut r = Race::new(tr.clone(), Mode::Single, 3, stufe, &grid, (9 + 97 * w + 1009 * stufe) as u32);
                        fahren(&mut r, platz);
                        let s = &r.ships[platz];
                        out.push((craft, s.place as f32, s.finish.is_some(), s.lost[1], s.lost[2] + s.lost[3]));
                    }
                }
            }
            out
        });
        let median: Vec<f32> = solo.iter().map(|s| {
            let mut t: Vec<f32> = s.iter().map(|c| c[1]).filter(|t| t.is_finite()).collect();
            t.sort_by(f32::total_cmp);
            t[t.len() / 2]
        }).collect();
        println!("SOLO: Abstand zum Streckenmedian in %, minus = schneller, dahinter beendete Fahrten von 12");
        println!("FELD: mittlerer Platz mit Standardfehler, Ankunft, Energieverlust Bande / Gegner");
        println!("Nr {:16} {:>5} | Tuning 0    | Tuning 0.5  | Tuning 1    | FELD Platz    im Ziel  Bande Gegner", "Gleiter", "kg");
        for &c in &wer {
            let mut line = format!("{:2} {:16} {:5} |", c + 1, CRAFTS[c].name, CRAFTS[c].weight);
            for k in 0..3 {
                let d: Vec<f32> = solo.iter().zip(&median).map(|(s, m)| (s[c][k] / m - 1.0) * 100.0).filter(|d| d.is_finite()).collect();
                line += &format!(" {:+6.2} {:2}/12|", d.iter().sum::<f32>() / d.len().max(1) as f32, d.len());
            }
            let v: Vec<_> = feld.iter().flatten().filter(|f| f.0 == c).collect();
            let n = v.len() as f32;
            let mittel = v.iter().map(|f| f.1).sum::<f32>() / n;
            let fehler = (v.iter().map(|f| (f.1 - mittel).powi(2)).sum::<f32>() / (n - 1.0).max(1.0) / n).sqrt();
            println!("{line} {mittel:5.1} ±{fehler:3.1} {:4}/{:<4} {:5.0} {:5.0}", v.iter().filter(|f| f.2).count(), v.len(),
                v.iter().map(|f| f.3).sum::<f32>() / n, v.iter().map(|f| f.4).sum::<f32>() / n);
        }
        // Je Strecke der schnellste Gleiter: immer derselbe Name heißt Dominanz.
        for (i, s) in solo.iter().enumerate() {
            let best = (0..30).filter(|&c| s[c][1].is_finite()).min_by(|&a, &b| s[a][1].total_cmp(&s[b][1])).unwrap();
            println!("{:16} schnellster solo: {}", track::TRACKS[i].name, CRAFTS[best].name);
        }
    }
