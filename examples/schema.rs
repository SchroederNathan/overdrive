//! The shapes the page build reads: the game's arguments, input and names, and the
//! seed `page.mjs` states.
use rogue_shooter_exact::{TheGame, SEED};

fn main() {
    use exact_game_core::{data::Shape, Data};
    // Use the canonical host record, including the engine's field order.
    fn wire(s: &Shape) -> String {
        match s {
            Shape::Record(r) => format!(
                "{{record:[{}]}}",
                r.fields
                    .iter()
                    .map(|f| format!("[{:?},{}]", f.name, wire(&f.shape)))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Shape::Seq(item, _) => format!("{{seq:{}}}", wire(item)),
            Shape::Str(_) => "'Str'".into(),
            Shape::U8 => "'U8'".into(),
            _ => panic!("unexpected host record field {s:?}. fix: extend the web schema"),
        }
    }
    let fields = [
        rogue_shooter_exact::PANEL,
        rogue_shooter_exact::TAB,
        rogue_shooter_exact::PULSE,
    ]
    .map(|publication| {
        let (name, shape) = publication.shape();
        format!("{name:?}:{}", wire(&shape))
    })
    .join(",");
    println!("export const publications = {{{fields}}};");
    use rogue_shooter_exact::preferences::{OPTIONS, PICTURE};
    let messages = [OPTIONS.shape(), PICTURE.shape()]
        .map(|(name, shape)| format!("{name:?}:{}", wire(&shape)))
        .join(",");
    println!("export const messagesIn = {{{messages}}};");
    println!("export const messagesOut = {{}};");
    println!("export const actions = ['map','one','two','three','four','five','six','seven','eight','nine','retry'];");
    println!(
        "export const bridgeWire = {};",
        wire(&Vec::<exact_game_web::HostRecord>::shape())
    );
    exact_game_web::schema::print::<TheGame>(SEED);
}
