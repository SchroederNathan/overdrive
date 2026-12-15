//! One shared sheet drives both pointer picking and drawing. Mouse movement is
//! measured in sheet units, independent of the display resolution.
use crate::build::{card_count, ShopAction, ShopAction::*, REPAIR, RESERVE};
type Rect = [f32; 4];

const CLOSE: Rect = [1050., 48., 179., 65.];
fn reroll(narrow: bool) -> Rect {
    if narrow {
        [460., 1024., 275., 60.]
    } else {
        [850., 684., 378., 59.]
    }
}

fn supply_button(i: usize, narrow: bool) -> Rect {
    if narrow {
        [402., 858. + i as f32 * 76., 337., 66.]
    } else {
        [52. + i as f32 * 399., 684., 378., 59.]
    }
}

fn mod_card(i: usize, narrow: bool) -> Rect {
    if narrow {
        [
            51. + (i % 2) as f32 * 351.,
            238. + (i / 2) as f32 * 155.,
            337.,
            142.,
        ]
    } else {
        [
            52. + (i % 3) as f32 * 399.,
            237. + (i / 3) as f32 * 147.,
            378.,
            134.,
        ]
    }
}

fn tab(i: usize, narrow: bool) -> Rect {
    if narrow {
        [51. + 234. * i as f32, 151., 220., 67.]
    } else {
        [52. + 399. * i as f32, 153., 378., 65.]
    }
}
fn card(i: usize) -> Rect {
    [52. + 399. * i as f32, 245., 378., 454.]
}

// Arsenal shows all eight cards at once.
fn grid_card(i: usize, narrow: bool) -> Rect {
    if narrow {
        [
            51. + (i % 2) as f32 * 351.,
            242. + (i / 2) as f32 * 194.,
            337.,
            180.,
        ]
    } else {
        [
            52. + (i % 4) as f32 * 298.,
            240. + (i / 4) as f32 * 238.,
            282.,
            222.,
        ]
    }
}

fn product_rect(tab: u8, i: usize, narrow: bool) -> Rect {
    match tab {
        0 => mod_card(i, narrow),
        1 => grid_card(i, narrow),
        _ if narrow => [51., 244. + 255. * i as f32, 688., 236.],
        _ => card(i),
    }
}
fn close(narrow: bool) -> Rect {
    if narrow {
        [565., 48., 177., 65.]
    } else {
        CLOSE
    }
}

pub(crate) fn shop_hit(pos: [f32; 2], page: u8) -> Option<ShopAction> {
    pick(pos, page, false)
}

fn pick([x, y]: [f32; 2], page: u8, narrow: bool) -> Option<ShopAction> {
    let hit = |[u, v, w, h]: Rect| x >= u && x <= u + w && y >= v && y <= v + h;
    if let Some(i) = (0..3).find(|&i| hit(tab(i, narrow))) {
        return Some(Tab(i as u8));
    }
    if let Some(i) = (0..card_count(page)).find(|&i| hit(product_rect(page, i, narrow))) {
        return Some(Pick(i));
    }
    if page == 0 {
        if hit(reroll(narrow)) {
            return Some(Reroll);
        }
        for i in 0..2 {
            if hit(supply_button(i, narrow)) {
                return Some(Pick(REPAIR + i));
            }
        }
    }
    hit(close(narrow)).then_some(Close)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_arsenal_and_mod_card_is_clickable_and_the_gaps_are_inert() {
        for tab in [0, 1] {
            for i in 0..card_count(tab) {
                let [x, y, w, h] = if tab == 1 {
                    grid_card(i, false)
                } else {
                    [
                        52. + (i % 3) as f32 * 399.,
                        237. + (i / 3) as f32 * 147.,
                        378.,
                        134.,
                    ]
                };
                assert_eq!(shop_hit([x + w / 2., y + h - 8.], tab), Some(Pick(i)));
                assert_eq!(shop_hit([x + w + 6., y + 20.], tab), None);
            }
            assert_eq!(shop_hit([1080., 716.], tab), (tab == 0).then_some(Reroll));
        }
    }

    #[test]
    fn tabs_purchases_reroll_and_resume_have_separate_targets() {
        for (point, action) in [
            ([200., 187.], Tab(0)),
            ([575., 187.], Tab(1)),
            ([1080., 187.], Tab(2)),
            ([205., 455.], Pick(3)),
            ([643., 540.], Pick(7)),
            ([1010., 571.], Pick(8)),
            ([199., 716.], Pick(9)),
            ([611., 716.], Pick(10)),
            ([1080., 716.], Reroll),
            ([1150., 85.], Close),
        ] {
            assert_eq!(
                shop_hit(point, 0),
                Some(action),
                "wrong target at {point:?}"
            );
        }
        for point in [
            [2., 2.],
            [640., 120.],
            [439., 187.],
            [900., 230.],
            [640., 895.],
            [60., 758.],
        ] {
            assert_eq!(shop_hit(point, 0), None);
        }
    }
}

use super::{illustration::accent, *};

fn wrap(text: &str, size: f32, room: f32) -> (&str, &str) {
    if width(size, text) <= room {
        return (text, "");
    }
    let mut at = text.len();
    let mut best = f32::MAX;
    for (i, _) in text.match_indices(' ') {
        let score = width(size, &text[..i]).max(width(size, &text[i + 1..]));
        if score < best {
            best = score;
            at = i;
        }
    }
    (&text[..at], text[at..].trim_start())
}

impl Hud<'_> {
    fn sheet(&mut self, rect: Rect, color: u32) {
        self.shape(rect, color, 1., 0, 0.);
    }

    fn action(&mut self, [x, y, w, h]: Rect, text: &str, hover: bool, tint: u32) {
        self.slab(x, y + 5., w, h, INK);
        self.slab(x, y, w, h, if hover { WHITE } else { tint });
        self.fit(x + w * 0.5, y + h * 0.5 - 12., 24., w - 35., INK, text);
    }

    pub(super) fn market(&mut self, s: &State) {
        // Keep the whole sheet inside the viewport. Touch has its own controls
        // along the lower edge, and the stacked sheet leaves space for them.
        let narrow = self.w / self.h < 1.04 && !s.shop.pointer;
        let (w, h) = if narrow { (790., 1340.) } else { (1280., 900.) };
        let k = (self.w / w).min(self.h / h);
        self.origin = [
            self.origin[0] + (self.w - w * k) * self.scale * 0.5,
            self.origin[1] + (self.h - h * k) * self.scale * 0.5,
        ];
        self.scale *= k;
        let hover = if s.shop.pointer {
            shop_hit(s.shop.cursor, s.shop.tab)
        } else {
            None
        };
        let n = s.perks.count_ones();
        let supply = n >= 8;
        let index = s.shop.tab as usize;
        let age = (s.shop.age % 4000) as f32;

        // Masthead, live wallet and the close target sit above the category rail.
        self.shape([26., 19., w - 52., h - 70.], INK, 0.89, 0, 0.);
        self.sheet([26., 19., w - 52., 6.], GOLD);
        self.shape([42., 49., 68., 65.], GOLD, 1., 9, 0.);
        self.label(117., 49., 55., WHITE, "BUILD");
        if !narrow {
            self.label(
                318.,
                55.,
                19.,
                GOLD,
                &format!(
                    "ROUND {:02}    /    {}",
                    s.wave.max(1),
                    if self.buddy.is_some() {
                        "RUN LIVE"
                    } else {
                        "RUN PAUSED"
                    }
                ),
            );
            self.label(
                317.,
                85.,
                20.,
                COOL,
                &format!(
                    "{}    +    {}",
                    NAMES[s.weapon as usize],
                    if s.power > 0 {
                        POWERS[s.power as usize]
                    } else {
                        "NO POWER"
                    }
                ),
            );
        }
        if self.buddy.is_some() && narrow {
            self.label(121., 111., 18., GOLD, "RUN LIVE");
        }
        let [bx, by, bw, bh] = close(narrow);
        self.action(
            [bx, by, bw, bh],
            if self.buddy.is_some() {
                "B    CLOSE"
            } else if TOUCH {
                "RESUME"
            } else {
                "B    RESUME"
            },
            hover == Some(Close),
            COOL,
        );
        let wallet = format!("{} CR", s.credits);
        self.fit(bx - 139., 57., 44., 222., GOLD, &wallet);

        for (i, title) in ["MODS", "ARSENAL", "POWERS"].iter().enumerate() {
            let [x, y, width, height] = tab(i, narrow);
            let active = i == index;
            let face = Slab::within([x, y, width, height]);
            self.paint(
                face,
                if active {
                    GOLD
                } else if hover == Some(Tab(i as u8)) {
                    STEEL
                } else {
                    NAVY
                },
                1.,
            );
            if active {
                self.paint(face.part(0., height - 4., face.w, 4.), 0xE88224, 1.);
            }
            let color = if active { INK } else { WHITE };
            self.fit(
                x + width * 0.5,
                y + 19.,
                27.,
                width - if narrow { 20. } else { 82. },
                color,
                title,
            );
            if !TOUCH && !narrow && i != index {
                let left = (i + 1) % 3 == index;
                let x = if left { x + 34. } else { x + width - 40. };
                self.slab(x - 14., y + 16., 32., 32., INK);
                self.centered(x + 2., y + 23., 18., WHITE, if left { "Q" } else { "E" });
            }
        }
        for i in 0..card_count(s.shop.tab) {
            let rect = product_rect(s.shop.tab, i, narrow);
            let hot = hover == Some(Pick(i));
            match index {
                0 => self.mod_offer(s, i, rect, hot, narrow),
                1 => self.arsenal_card(s, i, narrow, hot),
                _ => self.product(s, i, rect, hot, age, narrow),
            }
        }

        let mods = index == 0;
        let foot = if narrow {
            1024.
        } else if mods {
            755.
        } else {
            728.
        };
        if mods {
            for (i, slot) in [REPAIR, RESERVE].into_iter().enumerate() {
                let rect = supply_button(i, narrow);
                let item = s.offer(slot);
                let [x, y, w, h] = rect;
                let (key, benefit, tint) = if i == 0 {
                    (if TOUCH { "+" } else { "F" }, "+25 HP", GREEN)
                } else {
                    (if TOUCH { "+" } else { "G" }, "FILL TO 30", CYAN)
                };
                let available = item.status == "BUY" && item.price <= s.credits;
                let active = hover == Some(Pick(slot));
                let face = self.panel(rect, Some((7., tint)));
                if active {
                    self.paint(face, STEEL, 1.);
                }
                self.slab(x + 24., y + (h - 31.) * 0.5, 34., 31., tint);
                self.centered(x + 41., y + (h - 20.) * 0.5, 20., INK, key);
                let caption = format!("{}   /   {}", item.name, benefit);
                self.fit(x + w * 0.54 + 12., y + 8., 19., w - 100., WHITE, &caption);
                let price = if item.status == "BUY" {
                    format!("{} CR", item.price)
                } else {
                    item.status.into()
                };
                self.fit(
                    x + w * 0.54 + 12.,
                    y + h - 27.,
                    17.,
                    w - 100.,
                    if available { GOLD } else { COOL },
                    &price,
                );
            }
            if !supply {
                self.action(
                    reroll(narrow),
                    &format!(
                        "{}REROLL   {} CR",
                        if TOUCH { "" } else { "R    " },
                        s.reroll_price()
                    ),
                    hover == Some(Reroll),
                    if s.reroll_price() > s.credits {
                        COOL
                    } else {
                        GOLD
                    },
                );
            } else {
                let [x, y, w, _] = reroll(narrow);
                self.fit(x + w * 0.5, y + 15., 23., w - 16., GOLD, "MOD SLOTS FULL");
            }
        }
        let n_def = s.defense.count();
        let counter = format!("{n}/8 MODS    {n_def}/2 DEFENSE");
        self.fit(
            if narrow { 233. } else { 213. },
            foot + if narrow { 5. } else { 7. },
            21.,
            316.,
            WHITE,
            &counter,
        );
        let message = s.shop.message();
        let tip = match index {
            0 if supply => "SERVICES RESTOCK EACH ROUND",
            0 if n_def == 2 => "UPGRADE INSTALLED DEFENSES TO RANK II",
            0 => "REROLL CHANGES CARDS 1, 5 AND 9",
            1 => "SELECT AN EQUIPPED WEAPON TO UPGRADE",
            _ if TOUCH => "TAP THE BOLT TO CAST",
            _ => "T   CAST EQUIPPED POWER",
        };
        let feedback = if message.is_empty() { tip } else { message };
        let color = match message {
            "" => COOL,
            "EQUIPPED" | "UPGRADED" | "SUPPLY CLAIMED" | "MOD INSTALLED" | "DEFENSE INSTALLED"
            | "NEW OFFERS" => GREEN,
            _ => GOLD,
        };
        let row = if narrow { foot + 83. } else { foot + 6. };
        let hp = format!("{} HP    /    {} SHIELD", s.health, s.stored_shield());
        let (x, y) = if narrow {
            (233., foot + 34.)
        } else {
            (w - 181., row)
        };
        self.fit(x, y, 21., 247., CYAN, &hp);
        self.fit(
            w * 0.5,
            row,
            21.,
            if narrow { w - 130. } else { 504. },
            color,
            feedback,
        );
        // Show the actual loadout alongside the offers so a suggested
        // partner can be checked without leaving the shop.
        let (cols, cell_w, top) = if narrow {
            (4, 171., 1157.)
        } else {
            (8, 147., 795.)
        };
        let mut installed = installed_perks(s);
        for row in 0..n.div_ceil(cols) {
            let count = (n - row * cols).min(cols);
            let start = (w - count as f32 * cell_w) * 0.5;
            let y = top + row as f32 * 36.;
            for (i, (name, color)) in installed.by_ref().take(count as usize).enumerate() {
                let x = start + i as f32 * cell_w;
                self.slab(x, y, cell_w - 4., 24., NAVY);
                self.fit(
                    x + cell_w * 0.5 - 2.,
                    y + 4.,
                    16.,
                    cell_w - 20.,
                    color,
                    name,
                );
            }
        }
        if !narrow {
            self.fit(
                640.,
                if n > 0 { 825. } else { 804. },
                17.,
                930.,
                COOL,
                if TOUCH {
                    "TAP A CARD TO BUY, EQUIP OR UPGRADE"
                } else if self.buddy.is_some() {
                    "Q / E   BROWSE       B   CLOSE       P   PAUSE FOR BOTH"
                } else if mods {
                    "Q / E   BROWSE       1 - 9   INSTALL OR UPGRADE       B   RESUME"
                } else if index == 1 {
                    "Q / E   BROWSE       1 - 8   BUY OR EQUIP       B   RESUME"
                } else {
                    "Q / E   BROWSE       1 / 2 / 3   BUY OR EQUIP       B   RESUME"
                },
            );
        }
        if let Some([x, y]) = s.shop.pointer.then_some(s.shop.cursor) {
            self.shape([x, y, 29., 36.], WHITE, 1., 8, 0.);
        }
    }

    fn arsenal_card(&mut self, s: &State, i: usize, narrow: bool, hover: bool) {
        let item = s.offer(i);
        let [x, y, w, h] = grid_card(i, narrow);
        let mid = x + 0.5 * w;
        let rank = s.tier[item.id];
        let active = s.weapon as usize == item.id;
        let tint = accent(1, item.id);
        let edge = if hover {
            WHITE
        } else if active {
            tint
        } else {
            STEEL
        };
        let outline = if hover { 4. } else { 2. };
        self.sheet([x + 4., y + 6., w, h], INK);
        self.sheet(
            [x - outline, y - outline, w + 2. * outline, h + 2. * outline],
            edge,
        );
        self.sheet([x, y, w, h], NAVY);
        let top = if narrow { 71. } else { 104. };
        self.shape([x, y, w, top], tint, 1., 7, 0.);
        let span = if narrow { 158. } else { 210. };
        let (wave, _) = sin_cos(s.shop.age as f32 * 0.05 + i as f32);
        self.shape(
            [
                mid - span / 2.,
                y + top * 0.5 - span * 0.25 + wave * 2.,
                span,
                span / 2.,
            ],
            WHITE,
            1.,
            16 + item.id as u32,
            0.,
        );
        self.slab(x + 9., y + 7., 31., 28., INK);
        self.centered(x + 24., y + 11., 19., WHITE, &(i + 1).to_string());
        if rank > 0 {
            self.slab(x + w - 73., y + 7., 62., 25., INK);
            self.centered(
                x + w - 42.,
                y + 11.,
                16.,
                if active { GREEN } else { WHITE },
                &format!("MK {rank}"),
            );
        }
        let title = if active {
            format!("{}   /   IN USE", item.name)
        } else {
            item.name.to_string()
        };
        self.fit(
            mid,
            y + top + 7.,
            23.,
            w - 24.,
            if active { GREEN } else { WHITE },
            &title,
        );
        let note = if item.status == "UPGRADE" {
            format!(
                "MK {}   /   {}",
                rank + 1,
                crate::arsenal::UPGRADES[item.id][rank as usize - 1]
            )
        } else {
            item.detail.to_string()
        };
        self.fit(
            mid,
            y + top + 37.,
            17.,
            w - 19.,
            if active { tint } else { COOL },
            &note,
        );
        let action = if item.price > 0 {
            format!("{}    {} CR", item.status, item.price)
        } else {
            item.status.to_owned()
        };
        let fill = if hover {
            WHITE
        } else if item.price > s.credits {
            STEEL
        } else if rank > 0 {
            tint
        } else {
            GOLD
        };
        self.slab(x + 13., y + h - 44., w - 26., 34., fill);
        self.fit(
            mid,
            y + h - 36.,
            18.,
            w - 60.,
            if fill == STEEL { WHITE } else { INK },
            &action,
        );
    }

    fn product(&mut self, s: &State, i: usize, rect: Rect, hover: bool, age: f32, narrow: bool) {
        let item = s.offer(i);
        let rank = s.power_tier[item.id];
        let tint = accent(s.shop.tab, item.id);
        let ready = s.credits >= item.price;
        let active = matches!(item.status, "UPGRADE" | "EQUIPPED");
        let [x, y, w, h] = rect;
        let line = if hover {
            WHITE
        } else if active {
            tint
        } else {
            STEEL
        };
        let outline = if hover { 5. } else { 2. };
        self.sheet([x + 7., y + 9., w, h], INK);
        self.sheet(
            [x - outline, y - outline, w + outline * 2., h + outline * 2.],
            line,
        );
        self.sheet([x, y, w, h], NAVY);
        let (art_w, art_h) = if narrow { (209., h) } else { (w, 187.) };
        let art = [x, y, art_w, art_h];
        self.shape(art, tint, 1., 7, 0.);
        let birth = crate::arena::ease(s.shop.age as f32, 1. + i as f32 * 2., 15. + i as f32 * 2.);
        let lift = 15. + (1. - birth) * 3.;
        self.illustration(
            s.shop.tab,
            item.id,
            x + art_w * 0.5,
            y + art_h * 0.5 + lift,
            age,
            narrow,
        );
        self.slab(x + 10., y + 10., 41., 39., INK);
        self.centered(x + 31., y + 17., 24., WHITE, &(i + 1).to_string());
        let tag = if active {
            "EQUIPPED"
        } else if rank > 0 {
            "OWNED"
        } else {
            item.tag
        };
        let tag_w = width(17., tag) + 35.;
        self.slab(x + art_w - tag_w - 9., y + 12., tag_w, 32., INK);
        self.centered(
            x + art_w - tag_w * 0.5 - 9.,
            y + 19.,
            17.,
            if active { GREEN } else { WHITE },
            tag,
        );

        let (left, top, room) = if narrow {
            (x + art_w, y + 10., w - art_w)
        } else {
            (x, y + art_h + 14., w)
        };
        let mid = left + room * 0.5;
        let title = if rank > 0 {
            format!("{}    MK {}", item.name, rank)
        } else {
            item.name.to_owned()
        };
        self.fit(mid, top, 36., room - 32., WHITE, &title);
        let (a, b) = wrap(item.detail, 22., room - 44.);
        let first = top + if b.is_empty() { 64. } else { 50. };
        self.fit(mid, first, 22., room - 44., COOL, a);
        if !b.is_empty() {
            self.fit(mid, first + 28., 22., room - 44., COOL, b);
        }
        let note = if item.status == "UPGRADE" {
            format!("MK {}    /    +20% BASE DAMAGE", rank + 1)
        } else {
            let mut power = *s;
            power.power = item.id as u32;
            let ticks = crate::powers::cooldown(&power);
            let cents = ["", ".25", ".5", ".75"][((ticks % 60) / 15) as usize];
            format!("{}{}S COOLDOWN", ticks / 60, cents)
        };
        self.fit(mid, y + h - 113., 16., room - 48., tint, &note);
        let label = if item.status == "SOLD" || item.price == 0 {
            item.status.to_owned()
        } else if ready {
            format!("{}    {} CR", item.status, item.price)
        } else {
            format!(
                "{} CR    /    NEED {} MORE",
                item.price,
                item.price - s.credits
            )
        };
        let fill = if !ready {
            STEEL
        } else if item.price == 0 {
            tint
        } else {
            GOLD
        };
        let button = [left + 22., y + h - 78., room - 44., 59.];
        if !ready {
            let [u, v, width, height] = button;
            self.slab(u, v, width, height, fill);
            self.fit(
                mid,
                v + 17.,
                22.,
                width - 39.,
                if hover { GOLD } else { COOL },
                &label,
            );
        } else {
            self.action(button, &label, hover, fill);
        }
    }
}
