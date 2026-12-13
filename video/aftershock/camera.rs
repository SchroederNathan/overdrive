// Director build only. Animate only the renderer's copy of the view.
// The session, its input history and the scores always use the player's pose.
fn director(s: &mut State) {
    static RAIL: std::sync::OnceLock<Vec<[f32; 7]>> = std::sync::OnceLock::new();
    let rail = RAIL.get_or_init(|| {
        let Some(path) = std::env::var_os("CAMERA") else {
            return vec![];
        };
        std::fs::read_to_string(path)
            .expect("fix: generate the shot's camera rail")
            .lines()
            .map(|row| {
                row.split_whitespace()
                    .map(|s| s.parse().expect("fix: supply numeric camera values"))
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("fix: supply XYZ, yaw, pitch, roll and FOV")
            })
            .collect()
    });
    let n = std::env::var("FILM_FRAME")
        .ok()
        .and_then(|f| f.parse::<usize>().ok())
        .unwrap_or(0);
    s.prefs.detail = 2;
    if let Some(&[x, y, z, yaw, pitch, roll, fov]) = rail.get(n) {
        let mut body = crate::motion::Motion::default();
        body.x = x;
        body.y = y;
        body.z = z - (body.eye() - body.z);
        body.roll = roll;
        body.fov = fov - f32::from(s.prefs.fov).to_radians();
        s.yaw = yaw;
        s.pitch = pitch;
        s.body = body;
    }
}
