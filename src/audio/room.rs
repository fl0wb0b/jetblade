//! Raumklang: Tunnel und Röhren werfen Triebwerk und Schläge zurück.
//! Nachhall aus acht verkoppelten Laufzeiten, dazu wenige frühe Rückwürfe der Wände.

/// Klang des Orts. `wet` 0 heißt freies Feld.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub wet: f32,
    /// Nachhallzeit in Sekunden
    pub secs: f32,
    /// 0 dumpfer Beton, 1 heller Stahl und Glas
    pub bright: f32,
}

impl Place {
    pub const OPEN: Place = Place { wet: 0.0, secs: 0.7, bright: 0.4 };
    pub const TUNNEL: Place = Place { wet: 0.62, secs: 2.1, bright: 0.35 };
    pub const PIPE: Place = Place { wet: 0.55, secs: 1.3, bright: 0.85 };
    /// Häuserschlucht: kurzer, heller Rückwurf
    pub const CITY: Place = Place { wet: 0.10, secs: 0.8, bright: 0.6 };
}

impl Default for Place {
    fn default() -> Self {
        Self::OPEN
    }
}

/// Laufzeiten in ms, ohne gemeinsame Teiler, damit nichts pfeift.
const LINES: [f32; 8] = [31.7, 37.3, 41.9, 47.1, 53.3, 59.9, 67.7, 73.9];
/// Frühe Rückwürfe: Zeit in ms, Anteil links, Anteil rechts
const EARLY: [(f32, f32, f32); 6] = [(9.3, 0.50, 0.12), (13.1, 0.12, 0.46), (21.7, 0.34, 0.20), (27.9, 0.16, 0.32), (39.1, 0.22, 0.10), (46.3, 0.08, 0.20)];

pub struct Room {
    now: Place,
    rate: f32,
    lines: Vec<Vec<f32>>,
    at: usize,
    damp: [f32; 8],
    pre: Vec<[f32; 2]>,
    low: [f32; 2],
}

impl Room {
    pub fn new(rate: f32) -> Room {
        Room {
            now: Place::OPEN,
            rate,
            lines: LINES.iter().map(|ms| vec![0.0; (ms * 0.001 * rate) as usize]).collect(),
            at: 0,
            damp: [0.0; 8],
            pre: vec![[0.0; 2]; (0.05 * rate) as usize],
            low: [0.0; 2],
        }
    }

    /// Wie sehr der Raum gerade geschlossen klingt, 0 bis 1.
    pub fn closed(&self) -> f32 {
        (self.now.wet / Place::TUNNEL.wet).min(1.0)
    }

    /// Ein Abtastwert hinein, der Raumanteil heraus.
    pub fn run(&mut self, x: [f32; 2], to: Place, dt: f32) -> [f32; 2] {
        // Beim Einfahren schnell voll, beim Ausfahren klingt der Tunnel hinter dem Gleiter nach
        let n = &mut self.now;
        n.wet += (to.wet - n.wet) * dt * if to.wet > n.wet { 11.0 } else { 7.0 };
        n.secs += (to.secs - n.secs) * dt * if to.secs > n.secs { 8.0 } else { 0.8 };
        n.bright += (to.bright - n.bright) * dt * 4.0;
        let send = [x[0] * n.wet, x[1] * n.wet];
        let size = self.pre.len();
        self.pre[self.at % size] = send;
        let mut out = [0.0f32; 2];
        for (ms, l, r) in EARLY {
            let e = self.pre[(self.at + size - (ms * 0.001 * self.rate) as usize) % size];
            out[0] += e[0] * l + e[1] * r * 0.4;
            out[1] += e[1] * r + e[0] * l * 0.4;
        }
        let cut = ((1400.0 + 5200.0 * n.bright) * dt * 6.0).min(0.85);
        let mut y = [0.0f32; 8];
        for (k, line) in self.lines.iter().enumerate() {
            let v = line[self.at % line.len()];
            self.damp[k] += (v - self.damp[k]) * cut;
            // Abfall um 60 dB in `secs`
            y[k] = self.damp[k] * 10f32.powf(-3.0 * LINES[k] * 0.001 / n.secs);
        }
        let sum = y.iter().sum::<f32>() * 0.25;
        for (k, line) in self.lines.iter_mut().enumerate() {
            let i = self.at % line.len();
            line[i] = y[k] - sum + send[k % 2] * 0.5;
        }
        for k in 0..8 {
            out[k % 2] += y[k] * 0.42 * if k % 4 < 2 { 1.0 } else { -1.0 };
        }
        self.at = self.at.wrapping_add(1);
        // Tiefbass aus dem Hall nehmen, sonst dröhnt es alles zu
        for c in 0..2 {
            self.low[c] += (out[c] - self.low[c]) * (dt * 6.283 * 90.0).min(1.0);
            out[c] -= self.low[c];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Energie des Nachklangs in zwei Zeitfenstern nach einem kurzen Knall.
    fn tail(to: Place) -> [f32; 2] {
        let rate = 48_000.0;
        let mut r = Room::new(rate);
        for _ in 0..rate as usize {
            r.run([0.0; 2], to, 1.0 / rate);
        }
        let mut e = [0.0f32; 2];
        for i in 0..(rate * 3.0) as usize {
            let x = if i < 200 { 0.8 } else { 0.0 };
            let y = r.run([x, -x], to, 1.0 / rate);
            assert!(y[0].is_finite() && y[0].abs() < 2.0);
            let t = i as f32 / rate;
            if (0.1..0.5).contains(&t) { e[0] += y[0] * y[0] + y[1] * y[1] }
            if (2.2..2.6).contains(&t) { e[1] += y[0] * y[0] + y[1] * y[1] }
        }
        e
    }

    #[test]
    fn tunnel_rings_longer_than_pipe_and_open_field_is_dry() {
        let (open, tunnel, pipe) = (tail(Place::OPEN), tail(Place::TUNNEL), tail(Place::PIPE));
        assert_eq!(open, [0.0; 2]);
        assert!(tunnel[0] > 1e-4 && pipe[0] > 1e-4, "{tunnel:?} {pipe:?}");
        assert!(tunnel[1] / tunnel[0] > pipe[1] / pipe[0] * 3.0, "{tunnel:?} {pipe:?}");
        // klingt sicher ab, statt sich aufzuschaukeln
        assert!(tunnel[1] < tunnel[0] * 0.02);
    }
}
