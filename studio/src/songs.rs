//! Die Kompositionen. Alle Melodien, Riffs und Abläufe sind für dieses Spiel geschrieben.
//!
//! Riff, ein Zeichen je Sechzehntel, Tonhöhe über dem Taktgrundton:
//!   0-9, a-h  offener Powerchord     A-T  einzelner Ton     x  abgedämpfter Anschlag
//!   .  klingt weiter                 -    Pause
//! Melodie: Ton.Länge in Sechzehnteln, "r" = Pause, "~" = gebunden, "^" = hineingezogen, "|" = nur Lesehilfe.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Keys {
    None,
    Pad,
    /// Orgel mit Drehlautsprecher
    Organ,
    /// Sequenzer in Sechzehnteln
    Arp,
    /// gezupfte klare Gitarre
    Clean,
}

pub struct Sec {
    pub bars: usize,
    pub chords: &'static [i32],
    pub riff: &'static [&'static str],
    pub drums: &'static [&'static str],
    pub fill: &'static str,
    pub lead: &'static str,
    pub oct: i32,
    /// zweite Gitarre so viele Tonleiterstufen entfernt, 0 = keine
    pub harm: i32,
    pub keys: Keys,
}

pub struct Song {
    pub name: &'static str,
    pub bpm: f32,
    /// tiefster Gitarrenton
    pub root: i32,
    pub scale: [i32; 7],
    pub secs: Vec<Sec>,
    /// ab diesem Abschnitt wird wiederholt
    pub back: usize,
    /// Melodie von Synthesizer statt Gitarre
    pub synth_lead: bool,
}

const MOLL: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DUR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const PHRYG: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];

/// Schlagzeugtakte: K Bass, S Snare, H Hi-Hat zu, O offen, R Ride, B Ride-Glocke, C/D Becken, N China, 1-4 Toms.
pub fn drums(n: &str) -> &'static [(char, &'static str)] {
    match n {
        "still" => &[],
        "zaehl" => &[('H', "X...X...X...X...")],
        "acht" => &[('K', "x.....x.x.x....."), ('S', "....X.......X..."), ('H', "X.x.X.x.X.x.X.x.")],
        "acht2" => &[('K', "x.x...x.x..x..x."), ('S', "....X.......X..."), ('H', "X.x.X.x.X.x.X.x.")],
        "rock" => &[('K', "x.......x.x....."), ('S', "....X.......X..o"), ('O', "x...x...x...x...")],
        "galopp" => &[('K', "x.xxx.xxx.xxx.xx"), ('S', "....X.......X..."), ('H', "X.x.X.x.X.x.X.x.")],
        "jagd" => &[('K', "x...x...x...x..."), ('S', "..X...X...X...X."), ('R', "x.x.x.x.x.x.x.x.")],
        "doppel" => &[('K', "xxxxxxxxxxxxxxxx"), ('S', "....X.......X..."), ('B', "X...X...X...X...")],
        "doppel2" => &[('K', "xxxx..xxxx..xxxx"), ('S', "....X.......X..."), ('D', "x...x...x...x...")],
        "refrain" => &[('K', "x.x...x.x.x...x."), ('S', "....X.......X..."), ('D', "x...x...x...x...")],
        "refrain2" => &[('K', "x.xxx.x.x.xxx.x."), ('S', "....X.......X..."), ('B', "X...X...X...X...")],
        "halb" => &[('K', "x.....x....x..x."), ('S', "........X......."), ('N', "x...x...x...x...")],
        "halb2" => &[('K', "x..x..x......x.."), ('S', "........X......."), ('R', "X...x...X...x...")],
        "stampf" => &[('K', "x..xx.x.x..xx.x."), ('S', "....X.......X..."), ('N', "x...x...x...x...")],
        "takt" => &[('K', "x...x...x...x..."), ('S', "....X.......X..."), ('H', "xxXxxxXxxxXxxxXx")],
        "takt2" => &[('K', "x...x..xx...x..x"), ('S', "....X.......X..."), ('O', "..x...x...x...x.")],
        "ruhig" => &[('K', "x.........x....."), ('S', "........X......."), ('R', "x...x...x...x...")],
        "ruhig2" => &[('K', "x......x..x....."), ('S', "....X.......X..."), ('R', "X.x.x.x.X.x.x.x.")],
        "schlaege" => &[('K', "x.....x.....x..."), ('S', "............X.X."), ('C', "x.....x.........")],
        "f1" => &[('K', "x...x...x...x..."), ('S', "X.xxX..........."), ('1', "......xx........"), ('2', "........Xx......"), ('3', "..........xx...."), ('4', "............XxXx")],
        "f2" => &[('K', "x.x.x.x.x.x.x.x."), ('S', "x...X...XxXxXxXX"), ('H', "x.x.x.x.........")],
        "f3" => &[('K', "x.....x.....x.x."), ('S', "....X..X.xX....."), ('4', "...........xX.Xx"), ('1', "........x.......")],
        "f4" => &[('K', "xxxxxxxxxxxxxxxx"), ('S', "X..X..X..X..X.XX"), ('D', "x.....x.....x...")],
        _ => panic!("unbekannter Takt {n}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn s(bars: usize, chords: &'static [i32], riff: &'static [&'static str], drums: &'static [&'static str], fill: &'static str, lead: &'static str, oct: i32, harm: i32, keys: Keys) -> Sec {
    Sec { bars, chords, riff, drums, fill, lead, oct, harm, keys }
}

pub fn all() -> Vec<Song> {
    use Keys::*;
    let mut v = vec![];

    // ---------------------------------------------------------------- Menü
    const M0A: &str = "e5.6 d5.2 c5.4 a4.4 | c5.6 d5.2 e5.4 f5.4 | g5.8 ~e5.4 c5.4 | ^d5.12 r.4 |
        e5.6 d5.2 c5.4 a4.4 | c5.4 f5.4 a5.4 ~g5.4 | f5.6 e5.2 d5.4 f5.4 | ^e5.8 g#4.8";
    const M0B: &str = "^a5.8 g5.4 f5.4 | g5.6 f5.2 ~d5.8 | ^e5.12 c5.2 d5.2 | e5.4 a5.4 g5.4 ~e5.4 |
        f5.6 g5.2 a5.4 c6.4 | ^b5.6 a5.2 g5.4 d5.4 | e5.6 g5.2 c6.8 | ^b5.8 g#5.8";
    v.push(Song {
        name: "Flutlicht",
        bpm: 112.0,
        root: 45,
        scale: MOLL,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0, 8, 3, 10], &["----------------"], &["still"], "f3", "", 0, 0, Clean),
            s(8, &[0, 8, 3, 10, 0, 8, 5, 7], &["----------------"], &["ruhig"], "f3", M0A, 0, 0, Clean),
            s(8, &[8, 10, 0, 0, 8, 10, 3, 7], &["0.....0.0......."], &["rock"], "f1", M0B, 0, 0, Pad),
            s(8, &[0, 8, 3, 10], &["0.....0.....x.x.", "0.....0...0....."], &["ruhig2"], "f3", "", 0, 0, Clean),
            s(8, &[8, 10, 0, 0, 8, 10, 3, 7], &["0.....0.0......."], &["rock", "acht2"], "f2", M0B, 0, -2, Pad),
        ],
    });

    // ---------------------------------------------------------------- Bernsteinmeer
    const M1A: &str = "e5.6 g5.2 f#5.2 e5.2 b4.4 | e5.6 g5.2 a5.4 b5.4 | ^c6.6 b5.2 g5.4 e5.4 | a5.6 g5.2 f#5.4 d5.4 |
        e5.6 g5.2 f#5.2 e5.2 b4.4 | d5.4 g5.4 b5.4 d6.4 | c6.4 b5.4 a5.4 e5.4 | f#5.4 a5.4 ^b5.8";
    const M1B: &str = "^e6.8 d6.4 ~c6.4 | d6.6 c6.2 b5.4 a5.4 | ^b5.12 g5.2 a5.2 | b5.4 e6.4 d6.4 ~b5.4 |
        c6.6 d6.2 ^e6.8 | d6.6 c6.2 b5.4 a5.4 | b5.6 c6.2 d6.8 | ^d#6.8 b5.8";
    const M1S: &str = "a5.2 c6.2 e6.2 c6.2 a5.2 c6.2 ^e6.4 | e6.2 ~d6.2 ~c6.2 g5.2 c6.2 d6.2 ^e6.4 |
        b5.1 ~c6.1 ~b5.1 ~a5.1 g5.2 e5.2 g5.2 b5.2 ^e6.4 | d#6.4 ~b5.4 f#5.4 ~b5.4 |
        e6.2 ~c6.2 a5.2 c6.2 e6.2 ~c6.2 a5.2 e5.2 | g5.2 c6.2 g5.2 e5.2 g5.2 c6.2 d6.2 e6.2 |
        d6.1 ~e6.1 ~d6.1 ~b5.1 a5.1 ~b5.1 ~a5.1 ~g5.1 e5.2 g5.2 ^b5.4 | ^d#6.8 r.2 b5.2 c6.2 d#6.2";
    v.push(Song {
        name: "Bernsteinbrand",
        bpm: 178.0,
        root: 40,
        scale: MOLL,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0], &["0-------0-------", "0---0---0---5.3.", "0-------0-------", "0---0---2-2-2.5."], &["schlaege"], "f2", "", 0, 0, None),
            s(8, &[0], &["0.xxx.xxx.xx3.5.", "0.xxx.xxx.xx2.0.", "0.xxx.xxx.xx7.5.", "3...5...2...0..."], &["galopp"], "f1", "", 0, 0, None),
            s(8, &[0, 0, 8, 10, 0, 3, 5, 7], &["0.xxx.xxx.xxx.xx"], &["galopp"], "f3", M1A, -12, 0, None),
            s(8, &[8, 10, 0, 0, 8, 10, 3, 7], &["0.....0.x.0...x.", "0.....0.0...x.x."], &["refrain"], "f1", M1B, 0, 0, Pad),
            s(4, &[0], &["0.xxx.xxx.xx3.5.", "0.xxx.xxx.xx2.0.", "0.xxx.xxx.xx7.5.", "3...5...2...0..."], &["doppel"], "f2", "", 0, 0, None),
            s(8, &[0, 0, 8, 10, 0, 3, 5, 7], &["0.xxx.xxx.xxx.xx"], &["jagd"], "f3", M1A, -12, 2, None),
            s(8, &[5, 8, 0, 7, 5, 8, 0, 7], &["0.......0......."], &["halb"], "f1", M1S, 0, 0, Pad),
            s(8, &[8, 10, 0, 0, 8, 10, 3, 7], &["0.....0.x.0...x.", "0.....0.0...x.x."], &["refrain2"], "f4", M1B, 0, -2, Pad),
        ],
    });

    // ---------------------------------------------------------------- Korallenstadt
    const M2A: &str = "c#5.4 e5.4 ^a5.6 g5.2 | e5.6 d5.2 ~c#5.8 | d5.4 f#5.4 ^a5.6 b5.2 | a5.6 f#5.2 ~d5.8 |
        b4.4 d5.4 g5.6 a5.2 | f#5.4 a5.4 ^d6.4 a5.4 | c#6.6 b5.2 a5.4 e5.4 | b5.4 a5.4 ^b5.8";
    const M2B: &str = "f#5.4 a5.4 ^d6.6 c#6.2 | b5.4 g#5.4 e5.4 b5.4 | a5.6 b5.2 ^c#6.8 | c#6.4 b5.4 a5.4 ~f#5.4 |
        d6.6 c#6.2 b5.4 a5.4 | b5.6 c#6.2 d6.4 e6.4 | ^e6.8 ~c#6.4 a5.4 | a5.12 r.4";
    const M2S: &str = "a5.2 c6.1 ~a5.1 g5.2 e5.2 g5.2 a5.2 ^c6.4 | d6.2 ~c6.2 a5.2 g5.2 ^a5.8 |
        d6.2 e6.1 ~d6.1 c6.2 a5.2 c6.2 d6.2 ^e6.4 | d6.3 c6.3 a5.2 g5.4 ~e5.4 |
        g5.1 ~a5.1 ~g5.1 ~e5.1 d5.2 e5.2 g5.2 a5.2 b5.2 d6.2 | ^d6.6 c6.2 a5.4 f#5.4 |
        a5.2 c6.2 d6.2 c6.2 a5.2 c6.2 d6.2 e6.2 | ^e6.12 r.4";
    v.push(Song {
        name: "Salzlicht",
        bpm: 164.0,
        root: 45,
        scale: DUR,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0], &["0..0..x.5..5..3.", "0..0..x.a.a.5...", "0..0..x.5..5..3.", "0..0..3...5...7."], &["acht"], "f1", "", 0, 0, Organ),
            s(8, &[0], &["0..0..x.5..5..3.", "0..0..x.a.a.5...", "0..0..x.5..5..3.", "0..0..3...5..x3."], &["acht2"], "f3", "", 0, 0, Organ),
            s(8, &[0, 0, 5, 5, 10, 5, 0, 7], &["0...x.x.0.0.x.x."], &["acht"], "f1", M2A, 0, 0, Organ),
            s(8, &[5, 7, 9, 9, 5, 7, 0, 0], &["0...0...0..0..0."], &["refrain"], "f2", M2B, 0, 0, Organ),
            s(4, &[0], &["0..0..x.5..5..3.", "0..0..x.a.a.5..."], &["rock"], "f3", "", 0, 0, Organ),
            s(8, &[0, 0, 5, 5, 10, 5, 0, 7], &["0...x.x.0.0.x.x."], &["acht2"], "f1", M2A, 0, -2, Organ),
            s(8, &[0, 0, 5, 5, 10, 5, 0, 7], &["0..x0..x0..x0.x."], &["jagd"], "f4", M2S, 0, 0, Organ),
            s(8, &[5, 7, 9, 9, 5, 7, 0, 0], &["0...0...0..0..0."], &["refrain2"], "f2", M2B, 0, -2, Organ),
        ],
    });

    // ---------------------------------------------------------------- Eisnadel
    const M3A: &str = "d5.2 a5.2 f5.2 a5.2 d6.2 a5.2 f5.2 a5.2 | d5.2 bb5.2 f5.2 bb5.2 d6.2 bb5.2 f5.2 bb5.2 |
        d5.2 g5.2 bb5.2 g5.2 d6.2 bb5.2 g5.2 bb5.2 | c#5.2 a5.2 e5.2 a5.2 c#6.2 a5.2 e5.2 a5.2 |
        d5.2 a5.2 f5.2 a5.2 d6.2 e6.2 f6.2 d6.2 | bb5.2 d6.2 f6.2 d6.2 bb5.2 f5.2 d5.2 f5.2 |
        e5.2 g5.2 c6.2 g5.2 e6.2 c6.2 g5.2 e5.2 | a5.2 c#6.2 e6.2 c#6.2 ^a5.8";
    const M3B: &str = "^f5.12 d5.2 f5.2 | g5.6 a5.2 g5.4 ~e5.4 | ^a5.12 f5.2 a5.2 | d6.6 c6.2 a5.4 f5.4 |
        ^bb5.8 a5.4 g5.4 | c6.6 bb5.2 g5.4 e5.4 | a5.6 bb5.2 c6.4 f6.4 | ^e6.8 c#6.8";
    const M3S: &str = "d6.1 ~e6.1 ~d6.1 ~c6.1 bb5.1 ~c6.1 ~bb5.1 ~a5.1 g5.2 bb5.2 ^d6.4 | c#6.1 ~d6.1 ~c#6.1 ~a5.1 e5.2 a5.2 c#6.2 e6.2 ^a5.4 |
        f5.2 a5.2 d6.2 a5.2 f5.2 a5.2 d6.2 f6.2 | e6.4 ~d6.4 a5.8 |
        bb5.2 g5.2 d5.2 g5.2 bb5.2 d6.2 bb5.2 g5.2 | c6.2 g5.2 e5.2 g5.2 c6.2 e6.2 c6.2 g5.2 |
        a5.1 ~bb5.1 ~a5.1 ~g5.1 f5.2 a5.2 d6.2 e6.2 ^f6.4 | ^e6.8 c#6.4 a5.4";
    v.push(Song {
        name: "Nadelwind",
        bpm: 186.0,
        root: 38,
        scale: MOLL,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0, 0, 8, 7], &["0.......0......."], &["still", "zaehl"], "f2", "d6.4 a5.4 f5.4 a5.4 | d6.4 a5.4 f5.4 a5.4 | d6.4 bb5.4 f5.4 bb5.4 | c#6.4 a5.4 e5.4 a5.4", -12, 0, Pad),
            s(8, &[0], &["MxxKxxIxxHxxFxHx", "MxxKxxIxxHxxDxFx", "MxxKxxIxxHxxFxHx", "3...5...7...8..."], &["doppel2"], "f1", "", 0, 0, None),
            s(8, &[0, 8, 5, 7, 0, 8, 10, 7], &["xxx0..xxx0..xx0."], &["jagd"], "f3", M3A, -12, 2, None),
            s(8, &[8, 10, 0, 0, 5, 10, 3, 7], &["0.......0...x.x."], &["refrain2"], "f1", M3B, 0, 0, Pad),
            s(4, &[0], &["MxxKxxIxxHxxFxHx", "MxxKxxIxxHxxDxFx"], &["doppel2"], "f4", "", 0, 0, None),
            s(8, &[5, 7, 0, 0, 5, 10, 0, 7], &["0...x.x.0...x.x."], &["galopp"], "f3", M3S, 0, 0, None),
            s(8, &[0, 8, 5, 7, 0, 8, 10, 7], &["0..............."], &["halb2"], "f2", M3A, -12, 0, Pad),
            s(8, &[8, 10, 0, 0, 5, 10, 3, 7], &["0.......0...x.x."], &["doppel"], "f1", M3B, 0, -2, Pad),
        ],
    });

    // ---------------------------------------------------------------- Rostwüste
    const M4A: &str = "e5.6 ~f5.2 e5.4 b4.4 | e5.4 g5.4 f5.4 ~e5.4 | ^f5.6 g5.2 f5.4 c5.4 | a5.6 g5.2 ~f5.8 |
        e5.6 ~f5.2 e5.4 b4.4 | e5.4 g5.4 ^b5.4 g5.4 | d6.6 c6.2 b5.4 g5.4 | a5.4 g5.4 ~f5.8";
    const M4B: &str = "^c6.8 b5.4 a5.4 | e5.4 a5.4 ^c6.8 | b5.6 c6.2 ~g5.8 | e5.4 g5.4 c6.4 d6.4 |
        ^c6.8 a5.4 f5.4 | a5.6 g5.2 f5.4 a5.4 | ^g#5.12 f5.2 g#5.2 | b5.8 ~e5.8";
    v.push(Song {
        name: "Rostfresser",
        bpm: 158.0,
        root: 40,
        scale: PHRYG,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0], &["0..xx.1.0..xx.3.", "0..xx.1.3..1..0."], &["still", "zaehl"], "f1", "", 0, 0, None),
            s(8, &[0], &["0..xx.1.0..xx.3.", "0..xx.1.3..1..0.", "0..xx.1.0..xx.3.", "6...5...3...1..."], &["stampf"], "f3", "", 0, 0, None),
            s(8, &[0, 0, 1, 1, 0, 0, 3, 1], &["0..xx.x.0..xx.x."], &["acht2"], "f1", M4A, 0, 0, None),
            s(8, &[5, 5, 8, 8, 1, 1, 0, 0], &["0...x.x.0...x.x."], &["refrain"], "f2", M4B, 0, 0, Pad),
            s(8, &[0], &["0...x..x0..x.x.x", "0...x..x1...3...", "0...x..x0..x.x.x", "6.......1......."], &["halb"], "f3", "", 0, 0, Pad),
            s(8, &[0, 0, 1, 1, 0, 0, 3, 1], &["0.xxx.xxx.xxx.xx"], &["galopp"], "f4", M4A, 0, -2, None),
            s(8, &[5, 5, 8, 8, 1, 1, 0, 0], &["0...x.x.0...x.x."], &["refrain2"], "f1", M4B, 0, -2, Pad),
        ],
    });

    // ---------------------------------------------------------------- Nachtwerft
    const M5A: &str = "c#5.3 f#5.3 g#5.2 ^a5.8 | a5.3 g#5.3 f#5.2 ~d5.8 | e5.3 a5.3 b5.2 ^c#6.8 | b5.3 a5.3 g#5.2 ~e5.8 |
        c#5.3 f#5.3 g#5.2 ^a5.8 | d6.3 c#6.3 a5.2 ~f#5.8 | c#6.3 b5.3 a5.2 ~e5.8 | g#5.4 a5.4 ^b5.8";
    const M5B: &str = "^d6.6 c#6.2 b5.4 a5.4 | b5.6 g#5.2 e5.4 g#5.4 | ^c#6.12 a5.2 b5.2 | c#6.4 e6.4 ~a5.8 |
        d6.4 c#6.4 a5.4 d6.4 | e6.6 d6.2 b5.4 e6.4 | ^c#6.8 g#5.8 | f5.8 g#5.4 b5.4";
    v.push(Song {
        name: "Nachtschicht",
        bpm: 172.0,
        root: 42,
        scale: MOLL,
        back: 1,
        synth_lead: true,
        secs: vec![
            s(4, &[0, 8, 3, 10], &["----------------"], &["takt"], "f2", "", 0, 0, Arp),
            s(8, &[0, 8, 3, 10], &["0..x..0...x.x.x.", "0..x..0...0..0.."], &["takt2"], "f3", "", 0, 0, Arp),
            s(8, &[0, 8, 3, 10, 0, 8, 3, 10], &["x.xx.xx.x.xx.xx."], &["takt"], "f1", M5A, 0, 0, Arp),
            s(8, &[8, 10, 0, 3, 8, 10, 7, 7], &["0..0..0...0...x."], &["refrain"], "f2", M5B, 0, 0, Arp),
            s(8, &[0, 0, 8, 10], &["0---------------", "----------------", "0---------------", "0---------0.0.0."], &["halb2"], "f2", "", 0, 0, Arp),
            s(8, &[0, 8, 3, 10, 0, 8, 3, 10], &["0.xxx.xxx.xxx.xx"], &["galopp"], "f3", M5A, 0, -2, Arp),
            s(8, &[8, 10, 0, 3, 8, 10, 7, 7], &["0..0..0...0...x."], &["refrain2"], "f4", M5B, 0, -2, Arp),
        ],
    });

    // ---------------------------------------------------------------- Gewitterkrone
    const M6A: &str = "g5.2 g5.2 eb5.2 g5.2 ^c6.6 bb5.2 | g5.4 f5.2 eb5.2 d5.4 c5.4 | f5.2 f5.2 d5.2 f5.2 ^bb5.6 c6.2 | bb5.4 f5.4 ~d5.8 |
        eb5.2 eb5.2 c5.2 eb5.2 ^ab5.6 bb5.2 | c6.6 bb5.2 ab5.4 eb5.4 | d5.4 g5.4 b5.4 d6.4 | ^g5.8 f5.4 d5.4";
    const M6B: &str = "c6.6 d6.2 ^eb6.8 | d6.6 c6.2 bb5.4 f5.4 | g5.4 c6.4 ^eb6.6 d6.2 | eb6.4 d6.4 ~bb5.8 |
        c6.4 eb6.4 ab5.4 c6.4 | d6.6 eb6.2 ^f6.4 d6.4 | g5.4 b5.4 ^d6.8 | f6.6 eb6.2 d6.4 b5.4";
    const M6S: &str = "c6.1 ~d6.1 ~c6.1 ~bb5.1 g5.2 c6.2 eb6.2 c6.2 g5.2 eb5.2 | c5.2 eb5.2 g5.2 c6.2 ^eb6.8 |
        d6.1 ~eb6.1 ~d6.1 ~c6.1 bb5.2 f5.2 bb5.2 d6.2 ^f6.4 | f6.2 ~d6.2 bb5.2 f5.2 d5.2 f5.2 bb5.2 d6.2 |
        eb6.2 c6.2 ab5.2 c6.2 eb6.2 c6.2 ab5.2 eb5.2 | c6.1 ~d6.1 ~eb6.1 ~d6.1 c6.2 ab5.2 ^c6.8 |
        b5.2 d6.2 b5.2 g5.2 b5.2 d6.2 f6.2 d6.2 | ^g5.4 b5.4 d6.4 f6.4";
    v.push(Song {
        name: "Gegenwind",
        bpm: 196.0,
        root: 36,
        scale: MOLL,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0], &["xxxxxxxxxxxxxxxx", "xxxxxxxxxxxx3.2.", "xxxxxxxxxxxxxxxx", "8...7...3...2..."], &["zaehl", "schlaege"], "f4", "", 0, 0, None),
            s(8, &[0], &["xxxxxxxx3.2.0.x.", "xxxxxxxx7.5.3.x.", "xxxxxxxx3.2.0.x.", "8...7...3...2..."], &["jagd"], "f1", "", 0, 0, None),
            s(8, &[0, 0, 10, 10, 8, 8, 7, 7], &["0.xxx.xxx.xxx.xx"], &["doppel"], "f3", M6A, -12, 0, None),
            s(8, &[8, 10, 0, 3, 8, 10, 7, 7], &["0...xxxx0...xxxx"], &["refrain2"], "f1", M6B, 0, 0, Pad),
            s(4, &[0], &["xxxxxxxx3.2.0.x.", "xxxxxxxx7.5.3.x."], &["doppel2"], "f4", "", 0, 0, None),
            s(8, &[0, 0, 10, 10, 8, 8, 7, 7], &["0.....x.0.....x."], &["jagd"], "f2", M6S, 0, 0, None),
            s(8, &[0, 0, 10, 10, 8, 8, 7, 7], &["0...x..x0..x.x.x"], &["halb"], "f1", M6A, -12, 2, Pad),
            s(8, &[8, 10, 0, 3, 8, 10, 7, 7], &["0...xxxx0...xxxx"], &["doppel"], "f4", M6B, 0, -2, Pad),
        ],
    });
    // ---------------------------------------------------------------- Tiefblau
    const M7A: &str = "b4.4 e5.4 ^g#5.6 a5.2 | g#5.6 f#5.2 ~e5.8 | c#5.4 e5.4 ^a5.6 b5.2 | a5.4 g#5.4 ~e5.8 |
        f#5.4 a5.4 ^c#6.6 b5.2 | a5.6 g#5.2 f#5.4 a5.4 | b5.6 a5.2 f#5.4 d#5.4 | ^f#5.12 r.4";
    const M7B: &str = "^c#6.6 b5.2 a5.4 e5.4 | d#6.6 c#6.2 b5.8 | ^e6.6 d#6.2 b5.4 g#5.4 | c#6.4 b5.4 g#5.4 e5.4 |
        a5.4 b5.4 ^c#6.4 e6.4 | d#6.6 e6.2 d#6.4 b5.4 | ^e6.12 b5.2 c#6.2 | b5.8 ~g#5.8";
    const M7S: &str = "e5.2 g#5.2 b5.2 g#5.2 e6.2 b5.2 g#5.2 b5.2 | c#6.1 ~d#6.1 ~c#6.1 ~b5.1 g#5.2 b5.2 ^e6.8 |
        d6.2 b5.2 g5.2 b5.2 d6.2 e6.2 d6.2 b5.2 | ^d6.8 b5.4 g5.4 | c#6.2 a5.2 e5.2 a5.2 c#6.2 e6.2 c#6.2 a5.2 |
        b5.1 ~c#6.1 ~b5.1 ~a5.1 e5.2 a5.2 ^c#6.8 | d#6.2 b5.2 f#5.2 b5.2 d#6.2 e6.2 d#6.2 b5.2 | ^d#6.12 r.4";
    v.push(Song {
        name: "Offene See",
        bpm: 174.0,
        root: 40,
        scale: DUR,
        back: 1,
        synth_lead: false,
        secs: vec![
            s(4, &[0, 0, 5, 7], &["0.......0...0.0."], &["zaehl", "takt"], "f1", "", 0, 0, Arp),
            s(8, &[0, 0, 10, 5], &["0..0..0.x.0.5.7.", "0..0..0.x.0.x.x.", "0..0..0.x.0.x.x.", "0..0..0...0...x."], &["takt2"], "f3", "", 0, 0, Arp),
            s(8, &[0, 0, 5, 5, 2, 2, 7, 7], &["0..x0..x0..x0.x."], &["acht2"], "f1", M7A, 0, 0, Arp),
            s(8, &[5, 7, 0, 9, 5, 7, 0, 0], &["0...0...0..0..0."], &["refrain"], "f2", M7B, 0, 0, Pad),
            s(4, &[0, 0, 10, 5], &["0..0..0.x.0.5.7.", "0..0..0.x.0.x.x."], &["rock"], "f3", "", 0, 0, Arp),
            s(8, &[0, 0, 5, 5, 2, 2, 7, 7], &["0.xxx.xxx.xxx.xx"], &["galopp"], "f1", M7A, 0, -2, Arp),
            s(8, &[0, 0, 3, 3, 5, 5, 7, 7], &["0.....x.0.....x."], &["jagd"], "f4", M7S, 0, 0, Pad),
            s(8, &[5, 7, 0, 9, 5, 7, 0, 0], &["0...0...0..0..0."], &["refrain2"], "f2", M7B, 0, -2, Pad),
        ],
    });
    v
}

pub struct Note {
    pub at: usize,
    pub len: usize,
    pub midi: i32,
    pub tie: bool,
    pub bend: bool,
}

pub fn melody(src: &str, bars: usize) -> Vec<Note> {
    if src.is_empty() {
        return vec![];
    }
    let (mut out, mut at) = (vec![], 0);
    for (bar, b) in src.split('|').enumerate() {
        for w in b.split_whitespace() {
            let (n, l) = w.split_once('.').expect("Länge fehlt");
            let len: usize = l.parse().unwrap();
            let c = n.trim_start_matches(['~', '^']);
            if c != "r" {
                let p = "c.d.ef.g.a.b".find(&c[..1]).unwrap() as i32;
                let acc = c[1..].chars().map(|k| match k { '#' => 1, 'b' => -1, _ => 0 }).sum::<i32>();
                let o = c.chars().last().unwrap().to_digit(10).unwrap() as i32;
                out.push(Note { at, len, midi: 12 * (o + 1) + p + acc, tie: n.starts_with('~'), bend: n.starts_with('^') });
            }
            at += len;
        }
        assert_eq!(at, (bar + 1) * 16, "Takt {} geht nicht auf: {b}", bar + 1);
    }
    assert_eq!(at, bars * 16);
    out
}
