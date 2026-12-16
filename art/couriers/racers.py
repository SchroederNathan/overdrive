"""The second flight of four. The fitted layers use the original 20 joint pivots."""

from math import cos, pi, sin
from geometry import angle, Y, Z

colors = {
    "Mint": dict(
        night="163C3D",
        suit="275559",
        seam="94D4BD",
        shell="88DDC5",
        edge="D7FFF0",
        shade="46988B",
        lid="99E6C9",
        crown="DAFFED",
        cheek="63918B",
        trim="CFF3D0",
        band="334E51",
        lens="16282D",
        glass="203A41",
        gleam="FFDF38",
        light="FFFC96",
        cloth="489F8B",
        fold="97DFC2",
        hem="216257",
        warm="E0FFEB",
    ),
    "Dune": dict(
        night="372831",
        suit="514048",
        seam="AA7344",
        boot="533A38",
        shell="EF8B35",
        edge="FFBC6A",
        shade="984724",
        lid="F2933B",
        crown="FFCA7D",
        cheek="B7652C",
        trim="C38850",
        band="644337",
        steel="C0936E",
        warm="FFE4A8",
        lens="211F33",
        glass="39334A",
        gleam="34F1FA",
        light="B6FFFF",
        cloth="C68E55",
        fold="F8D190",
        hem="824837",
    ),
    "Iris": dict(
        night="311F40",
        suit="593657",
        seam="C284AB",
        boot="422B45",
        shell="F8509B",
        edge="FF9FCC",
        shade="AE266B",
        lid="ED367F",
        crown="FF90B1",
        cheek="B82D71",
        trim="FF9EBC",
        band="714A66",
        warm="FEE5F7",
        steel="FFF2F7",
        lens="101C35",
        glass="252A45",
        gleam="36F2FF",
        light="BEFFFF",
        cloth="D52480",
        fold="FC6199",
        hem="8C2252",
    ),
    "Rook": dict(
        night="132643",
        suit="29456E",
        seam="6C92BB",
        boot="142A49",
        shell="427CCE",
        edge="9BD4FF",
        shade="20437A",
        lid="355DA1",
        crown="92C3FF",
        cheek="315494",
        trim="9CCAFF",
        band="1B365A",
        warm="C4E9FF",
        steel="CCE5FF",
        lens="101931",
        glass="263A56",
        gleam="FFE932",
        light="FFFB9D",
        cloth="1E4485",
        fold="4777B6",
        hem="112D5F",
    ),
}


def helmet(m, name):
    m.joint = 2
    if name == "Mint":
        for s in (-1, 1):
            m.loft(
                (s * 0.142, -0.017, 1.649),
                [
                    (0, 0.022, 0.046),
                    (0.053, 0.025, 0.055, -0.012, s * 0.017),
                    (0.132, 0.022, 0.043, -0.074, s * 0.024),
                    (0.218, 0.006, 0.009, -0.16, s * 0.046),
                ],
                ["shade", "band", "cheek"],
                8,
                0.71,
            )
            m.strip(
                [
                    (s * 0.154, 0.023, 1.665),
                    (s * 0.17, 0.005, 1.73),
                    (s * 0.181, -0.087, 1.811),
                    (s * 0.186, -0.175, 1.861),
                ],
                [0.018, 0.018, 0.011, 0.003],
                0.01,
                "edge",
            )
            m.strip(
                [
                    (s * 0.083, 0.13, 1.584),
                    (s * 0.098, 0.127, 1.556),
                    (s * 0.035, 0.136, 1.501),
                ],
                [0.032, 0.044, 0.014],
                0.015,
                "warm",
                Z,
            )
        m.strip(
            [
                (0, 0.158, 1.741),
                (0, 0.08, 1.813),
                (0, -0.04, 1.824),
                (0, -0.133, 1.768),
            ],
            [0.004, 0.022, 0.034, 0.012],
            0.007,
            "shade",
        )
    elif name == "Dune":
        m.strip(
            [
                (0, 0.164, 1.729),
                (0, 0.119, 1.79),
                (0, 0.05, 1.821),
                (0, -0.035, 1.828),
                (0, -0.125, 1.782),
                (0, -0.164, 1.704),
                (0, -0.155, 1.62),
            ],
            0.064,
            0.012,
            "band",
        )
        m.window(
            [
                (1.685, 0.183, 0.221, 0.012, 0.022),
                (1.701, 0.181, 0.214, 0.01, 0.022),
                (1.737, 0.135, 0.167, -0.017, 0.012),
            ],
            "warm",
            1.14,
            16,
        )
        m.window(
            [(1.68, 0.184, 0.218, 0.012, 0.023), (1.688, 0.183, 0.221, 0.011, 0.023)],
            "band",
            1.14,
            16,
        )
        for s in (-1, 1):
            for x1, x2, r, c in [
                (0.137, 0.177, 0.086, "band"),
                (0.176, 0.203, 0.073, "edge"),
                (0.2, 0.215, 0.061, "trim"),
                (0.214, 0.222, 0.046, "ink"),
                (0.219, 0.226, 0.029, "cheek"),
            ]:
                m.barrel(
                    (s * x1, -0.01, 1.644),
                    (s * x2, -0.01, 1.644),
                    r,
                    c,
                    14,
                )
            for j in range(3):
                m.box(
                    (s * 0.228, -0.009, 1.644 + 0.017 * (j - 1)),
                    (0.006, 0.049, 0.007),
                    "night",
                )
    elif name == "Iris":
        for a, b, r, c in [
            (0.141, 0.188, 0.09, "ink"),
            (0.186, 0.198, 0.078, "lens"),
            (0.197, 0.205, 0.061, "gleam"),
            (0.202, 0.21, 0.052, "glass"),
            (0.209, 0.216, 0.043, "light"),
        ]:
            m.barrel((0, a, 1.636), (0, b, 1.636), r, c, 20)
        for s in (-1, 1):
            for j in range(3):
                m.loft(
                    (s * 0.162, -0.022, 1.665 - j * 0.023),
                    [
                        (0, 0.016, 0.035),
                        (0.05, 0.021, 0.042, -0.038, s * 0.014),
                        (
                            0.2 - j * 0.046,
                            0.005,
                            0.006,
                            -0.153,
                            s * (0.049 + j * 0.012),
                        ),
                    ],
                    ["cheek", "warm" if j % 2 == 0 else "steel"],
                    8,
                    0.7,
                )
            m.barrel((s * 0.16, 0, 1.646), (s * 0.193, 0, 1.646), 0.055, "warm", 14)
    elif name == "Rook":
        m.loft(
            (0, 0, 0),
            [
                (1.701, 0.159, 0.169),
                (1.72, 0.177, 0.178),
                (1.794, 0.165, 0.168),
                (1.82, 0.15, 0.143),
            ],
            ["shade", "lid", "shell"],
            12,
            0.68,
        )
        for j in range(8):
            a = j * pi / 4
            m.box(
                (0.144 * sin(a), 0.154 * cos(a), 1.818),
                (0.079, 0.055, 0.095),
                "lid",
                0.009,
                angle("Z", -a),
            )
            m.box(
                (0.144 * sin(a), 0.154 * cos(a), 1.862),
                (0.078, 0.055, 0.015),
                "edge",
                0.005,
                angle("Z", -a),
            )
        for s in (-1, 1):
            m.strip(
                [
                    (s * 0.145, 0.038, 1.662),
                    (s * 0.1, 0.143, 1.598),
                    (s * 0.052, 0.154, 1.525),
                ],
                [0.051, 0.045, 0.061],
                0.018,
                "warm",
                Z,
            )
            m.box((s * 0.169, 0, 1.65), (0.049, 0.106, 0.104), "shade", 0.016)
            m.box((s * 0.193, 0, 1.65), (0.021, 0.079, 0.08), "shell", 0.012)
            m.joint = 3 if s < 0 else 6
            m.box(
                (s * 0.262, 0, 1.387),
                (0.193, 0.233, 0.172),
                "shell",
                0.037,
                angle("Y", -s * 0.38),
            )
            m.box(
                (s * 0.279, 0, 1.456),
                (0.132, 0.214, 0.057),
                "edge",
                0.017,
                angle("Y", -s * 0.38),
            )
            m.joint = 2
