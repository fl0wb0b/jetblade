//! Der Bildausschnitt gehört immer demselben Spieler. Nur das Motiv
//! wechselt, unabhängig von dessen Eingaben und persönlicher Rennanalyse.
use super::*;

impl Cam {
    pub(super) fn new() -> Self {
        Self {
            pos: Vec3::ZERO,
            fwd: Vec3::Z,
            up: Vec3::Y,
            fov: 70.,
            shake: 0.,
            fresh: true,
            watching: false,
        }
    }

    pub(super) fn spectate(&mut self, r: &Race, h: usize, reduced: bool, dt: f32) -> bool {
        // Im Duell der Zweite am Bildschirm, im Netzwerkrennen die übrigen Spieler
        let guest = |s: &&Ship| s.seat.is_some() && s.human != Some(h);
        if !r.ships.iter().any(|s| guest(&s)) {
            return false;
        }
        let racing = |s: &Ship| s.active() && s.finish.is_none();
        let own = r.ships.iter().find(|s| s.human == Some(h));
        if own.is_some_and(racing) {
            return false;
        }
        let other = r.ships.iter().find(|s| guest(s) && racing(s));
        // Reguläre Zielkamera des letzten Fahrers erhalten. Bestehende
        // Zuschaueransicht ohne gültiges Ziel bis zur Wertung stehen lassen.
        if other.is_none() && !self.watching && own.is_some_and(Ship::active) {
            return false;
        }
        self.shake = 0.;
        let first = !self.watching;
        self.watching = true;
        if let Some(s) = other {
            // Bahnrahmen statt Roll-, Ramm- oder Drehbewegung des Modells.
            // Kein Flug zwischen möglicherweise weit entfernten Fahrzeugen.
            let (at, tangent, normal, _) = surface(
                &r.track,
                s.s + s.vs * r.lag,
                s.x + s.vx * r.lag,
                s.h.max(0.),
            );
            let k = if first { 1. } else { 1. - (-12. * dt).exp() };
            let forward = (tangent - normal * 0.21).normalize_or(tangent);
            let dir = self.fwd.lerp(forward, k).normalize_or(forward);
            let up = self.up.lerp(normal, k).normalize_or(normal);
            let pos = at - dir * 16. + up * 2.7;
            if pos.is_finite() && dir.cross(up).length_squared() > 0.25 {
                self.pos = pos;
                self.fwd = dir;
                self.up = up;
                self.fov = if reduced { 68. } else { 64. };
                self.fresh = false;
            }
        }
        if self.fresh {
            let start = r.track.at(0.);
            self.pos = start.pos + start.u * 5.;
            self.fwd = start.t;
            self.up = start.u;
            self.fov = 68.;
            self.fresh = false;
        }
        true
    }
}
