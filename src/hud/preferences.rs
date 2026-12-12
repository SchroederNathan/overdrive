use super::*;

impl Hud<'_> {
    pub(super) fn settings(&mut self, s: &State) {
        let x = self.w * 0.5;
        let y = self.h * 0.5 - 334.;
        self.title(
            y,
            "RUN PAUSED",
            "SETTINGS",
            "W / S   SELECT      A / D   CHANGE      R   DEFAULTS",
            GOLD,
        );
        for (i, (name, value, min, max, _)) in s.prefs.rows().into_iter().enumerate() {
            let top = y + 192. + 50. * i as f32;
            let focus = s.options.selected as usize == i;
            self.slab(x - 325., top, 650., 47., if focus { GOLD } else { NAVY });
            let ink = if focus { INK } else { WHITE };
            self.label(x - 297., top + 12., 22., ink, name);
            let label = match i {
                0 => format!("{value} DEG"),
                1 => ["NEAR", "FAR", "ULTRA"][value as usize].to_owned(),
                2 | 5 => ["OFF", "ON"][value as usize].to_owned(),
                7 => ["E", "Z", "H"][value as usize].to_owned(),
                _ => format!("{value}%"),
            };
            self.meter(
                [x - 55., top + 19., 213., 10.],
                (value - min) as f32 / (max - min) as f32,
                CYAN,
                0,
            );
            self.centered(x + 235., top + 12., 22., ink, &label);
        }
        self.tag(x, y + 610., GOLD, "O   BACK      P   RESUME");
    }
}
