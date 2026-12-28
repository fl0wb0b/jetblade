use super::*;

/// Ein gemeinsamer Entwurf für Maus, Text, Raster und OpenGL-Viewports.
#[derive(Clone, Copy)]
pub(in crate::app) struct Layout {
    pub z: f32,

    pub area: Rect,
    pub duel: bool,
    pub tuning: bool,
}
impl Layout {
    pub fn new(full: Rect, duel: bool, tuning: bool) -> Self {
        let z = (full.height() / 720.).min(full.width() / 1190.).max(0.001);
        let area =
            Rect::from_center_size(full.center(), vec2(full.width().min(1460. * z), 720. * z));
        Self {
            z,
            area,
            duel,
            tuning,
        }
    }
    pub fn players(self) -> usize {
        1 + self.duel as usize
    }
    pub fn rect(self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.area.min + vec2(x, y) * self.z, vec2(w, h) * self.z)
    }
    pub fn width(self) -> f32 {
        self.area.width() / self.z
    }
    pub fn panel(self, h: usize) -> Rect {
        let w = if self.duel {
            (self.width() - 62.) / 2.
        } else {
            self.width() - 48.
        };
        self.rect(
            24. + (w + 14.) * h as f32,
            72.,
            w,
            if self.tuning { 566. } else { 304. },
        )
    }
    pub fn within(self, r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(r.min + vec2(x, y) * self.z, vec2(w, h) * self.z)
    }
    pub fn preview(self, h: usize) -> Rect {
        let b = self.panel(h);
        let w = b.width() / self.z;
        match (self.tuning, self.duel) {
            (false, false) => self.within(b, 277., 0., w - 597., 252.),
            (false, true) => self.within(b, 176., 34., w - 177., 164.),
            (true, false) => self.within(b, 0., 0., w * 0.57, 337.),
            (true, true) => self.within(b, 1., 35., w - 2., 192.),
        }
    }
    pub fn portrait(self, h: usize) -> Rect {
        self.within(
            self.panel(h),
            if self.duel { 2. } else { 5. },
            if self.duel { 34. } else { 0. },
            if self.duel { 164. } else { 252. },
            if self.duel { 164. } else { 252. },
        )
    }
    pub fn cell(self, i: usize) -> Rect {
        self.rect(
            self.width() * 0.5 - 431. + 87. * (i % 10) as f32,
            394. + 86. * (i / 10) as f32,
            79.,
            79.,
        )
    }
    pub fn side(self, h: usize) -> Rect {
        let w = (self.width() - 916.) * 0.5 - 14.;
        self.rect(
            if h == 0 { 24. } else { self.width() - w - 24. },
            394.,
            w,
            251.,
        )
    }
    pub fn mouse(self, h: usize) -> Rect {
        let side = self.side(h);
        self.within(side, 0., 166., side.width() / self.z, 40.)
    }
    pub fn slider(self, h: usize) -> Rect {
        let b = self.panel(h);
        let w = b.width() / self.z;
        if self.duel {
            self.within(b, 29., 450., w - 58., 34.)
        } else {
            self.within(b, 32., 463., w * 0.72 - 64., 42.)
        }
    }
    pub fn rail(self, h: usize) -> std::ops::RangeInclusive<f32> {
        let r = self.slider(h).shrink(10. * self.z);
        r.left()..=r.right()
    }
    pub fn reset(self, h: usize) -> Rect {
        let b = self.panel(h);
        let w = b.width() / self.z;
        if self.duel {
            self.within(b, 0.5 * w - 137., 519., 274., 39.)
        } else {
            self.within(b, 0.72 * w + 16., 460., 0.28 * w - 48., 48.)
        }
    }
    pub fn back(self) -> Rect {
        self.rect(24., 663., 158., 43.)
    }
    pub fn confirm(self, h: usize) -> Rect {
        let w = if self.duel { 217. } else { 265. };
        let x = if self.duel && h == 0 {
            202.
        } else {
            self.width() - 24. - w
        };
        self.rect(x, 663., w, 43.)
    }
}
