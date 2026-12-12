//! Exact3's page builder uses these names to report audio errors.
fn main() {
    let bank = rogue_shooter_exact::audio::sounds();
    let buses = bank.buses().map(|(id, name)| (id.0, name));
    let sounds = bank.sounds().map(|(id, name)| (id.0, name));
    let rows: Vec<_> = buses
        .chain(sounds)
        .map(|(id, name)| format!(r#""{id:#018x}":{name:?}"#))
        .collect();
    println!("{{{}}}", rows.join(","));
}
