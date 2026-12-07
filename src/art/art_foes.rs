//! All 47 enemy and boss illustrations (`FOE_ART` from `kds_cards_pixel.js`).

use std::f64::consts::{FRAC_PI_2, PI};

use super::pix::*;

pub const FOE_ART_KEYS: &[&str] = &[
    "rat",
    "ratking",
    "possum",
    "skunk",
    "medic",
    "dog",
    "ratula",
    "wingrat",
    "bat",
    "pigeon",
    "magpie",
    "wasp",
    "pterano",
    "whelp",
    "wyrm",
    "scoville",
    "frost",
    "hydra",
    "anchovy",
    "turtle",
    "snail",
    "trex",
    "tricera",
    "stego",
    "shellosaur",
    "gorgonzilla",
    "tomato",
    "pineapple",
    "wheel",
    "brioche",
    "yeastbeast",
    "deepdish",
    "cardinal_calzone",
    "towerofpizza",
    "vesuvioli",
    "kraken",
    "mothzarella",
    "inspector",
    "phantom",
    "mothership",
    "ganondough_avatar",
    // 5 rival pizzeria bosses
    "greasy_gus",
    "frostbite_franny",
    "wacky_wendell",
    "mr_margin",
    "nonna_nera",
    // friendly/mirror token foe
    "kitten_slice",
];

pub fn scene_for(id: &str) -> Option<&'static str> {
    match id {
        "rat" | "ratking" | "possum" | "yeastbeast" => Some("sewer"),
        "skunk" | "hydra" => Some("truffle"),
        "medic" | "dog" | "tomato" | "wheel" | "inspector" | "greasy_gus" => Some("kitchen"),
        "ratula" | "wingrat" | "bat" | "cardinal_calzone" | "phantom" => Some("crypt"),
        "pigeon" | "magpie" | "pterano" | "towerofpizza" | "mr_margin" => Some("sky"),
        "wasp" | "mothzarella" => Some("basil"),
        "whelp" | "wyrm" | "scoville" | "vesuvioli" => Some("volcano"),
        "frost" | "gorgonzilla" | "frostbite_franny" => Some("oven"),
        "anchovy" | "turtle" | "snail" | "kraken" => Some("sea"),
        "trex" | "tricera" | "stego" | "shellosaur" | "pineapple" => Some("jungle"),
        "brioche" | "kitten_slice" => Some("mozzarella"),
        "deepdish" => Some("iron"),
        "mothership" | "wacky_wendell" => Some("space"),
        "ganondough_avatar" | "nonna_nera" => Some("shadow"),
        _ => None,
    }
}

pub fn draw(id: &str, p: &mut PixelCtx, f: u8) -> bool {
    let ff = f as f64;
    match id {
        "rat" => {
            rodent(p, f, RodentOpts::default());
            true
        }
        "ratking" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: [hex(0x171020), hex(0x3e3650), hex(0x625878), hex(0x8e84a4), hex(0xc4bcd8)],
                    eyes: hex(0xffb42a),
                    hat: Some(Box::new(|s, _, x, y| crown(s, x, y))),
                    behind: Some(Box::new(|s, _, _, _| cape(s, 20.0, 0.0, ramp::RED, None))),
                    front: Some(Box::new(|s, _, _, _| {
                        for i in -3..=3 {
                            let fi = i as f64;
                            solid(s, &sh_e(20.0 + fi * 3.2, 29.6 - fi.abs() * 0.6, 2.2, 1.9), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
                        }
                        for i in [-2.0, 0.0, 2.0] {
                            s.set(20.0 + i * 3.0, 29.0, INK);
                        }
                        coin(s, 20.0, 34.0, 2.8);
                    })),
                    ..Default::default()
                },
            );
            true
        }
        "possum" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: [hex(0x1a161e), hex(0x57525f), hex(0x86808e), hex(0xb4aebc), hex(0xe2dce8)],
                    mask: Some(ramp::WHITE),
                    eyes: hex(0xff9aa8),
                    look: "calm",
                    ..Default::default()
                },
            );
            true
        }
        "skunk" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: ramp::BLACK,
                    eyes: hex(0xccff3a),
                    stripe: true,
                    bushy: true,
                    paws: [hex(0x050608), hex(0x272c38), hex(0x454c5e), hex(0x6c748a), hex(0xa8b0c4)],
                    ..Default::default()
                },
            );
            for (x, y) in [(5.0, 28.0), (8.0, 33.0), (3.0, 35.0)] {
                glow(Some(&mut p.light), &mut p.back, x, y - ff, 4.0, hex(0xa4e43c), 0.6);
            }
            true
        }
        "medic" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: ramp::WHITE,
                    eyes: hex(0xff5a7a),
                    hat: Some(Box::new(|s, _, x, y| {
                        solid(s, &sh_p(&[(x - 6.0, y - 7.0), (x - 5.0, y - 13.0), (x + 5.0, y - 13.0), (x + 6.0, y - 7.0)]), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
                        fill(s, &sh_u(vec![sh_r(x - 1.0, y - 12.0, 2.0, 5.0), sh_r(x - 3.0, y - 11.0, 6.0, 2.0)]), ramp::RED[2]);
                    })),
                    front: Some(Box::new(|s, _, _, _| {
                        solid(s, &sh_r(24.0, 29.0, 12.0, 9.0), ramp::CREAM, SolidOpts::default().no_spec().depth(1));
                        path(s, ramp::BLACK[2], &[(27.0, 29.0), (27.0, 27.0), (32.0, 27.0), (32.0, 29.0)]);
                        fill(s, &sh_u(vec![sh_r(29.0, 31.0, 2.0, 6.0), sh_r(27.0, 33.0, 6.0, 2.0)]), ramp::RED[2]);
                    })),
                    ..Default::default()
                },
            );
            true
        }
        "dog" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: ramp::DRUID,
                    belly: Some(ramp::DOUGH),
                    floppy: Some(ramp::WOOD),
                    eyes: hex(0x5c2c08),
                    look: "cute",
                    tongue: true,
                    nose: ramp::BLACK,
                    wag: Some(ramp::DRUID),
                    paws: ramp::DOUGH,
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_l(2.0, &[(13.0, 29.0), (20.0, 30.0), (27.0, 29.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            coin(&mut p.s, 20.0, 32.0, 2.0);
            true
        }
        "ratula" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: ramp::VAMP,
                    belly: Some(ramp::RAT),
                    eyes: hex(0xff2a2a),
                    fangs: true,
                    behind: Some(Box::new(|s, _, _, _| cape(s, 20.0, 0.0, ramp::VAMP, Some(ramp::RED)))),
                    front: Some(Box::new(|s, _, _, _| {
                        coin(s, 20.0, 31.0, 2.8);
                        dots(s, hex(0xff2a3a), &[(19.0, 31.0), (20.0, 31.0)]);
                    })),
                    ..Default::default()
                },
            );
            bloom(&mut p.light, 20.0, 31.0, 3.0, hex(0xff2a3a));
            true
        }
        "wingrat" => {
            rodent(
                p,
                f,
                RodentOpts {
                    fur: [hex(0x1a0e2a), hex(0x483468), hex(0x6e5894), hex(0x9c86c0), hex(0xd0c0ec)],
                    eyes: hex(0xff5ad0),
                    fangs: true,
                    behind: Some(Box::new(move |s, _, _, _| bat_wings(s, 20.0, 22.0, ramp::VIOLET, 19.0, ff))),
                    ..Default::default()
                },
            );
            true
        }
        "bat" => {
            let y = ff * 2.0;
            let fur_rmp: Ramp = [hex(0x140a26), hex(0x3a2860), hex(0x5c448c), hex(0x8a70bc), hex(0xc4aeea)];
            bat_wings(&mut p.s, 20.0, 22.0 + y, ramp::VIOLET, 20.0, ff * 2.0);
            solid(&mut p.s, &sh_e(20.0, 27.0 + y, 6.0, 7.0), fur_rmp, SolidOpts::default().depth(2));
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_p(&[(20.0 + d * 2.0, 13.0 + y), (20.0 + d * 9.0, 2.0 + y), (20.0 + d * 9.0, 17.0 + y)]), fur_rmp, SolidOpts::default().no_spec().depth(1));
                fill(&mut p.s, &sh_p(&[(20.0 + d * 4.6, 12.0 + y), (20.0 + d * 7.8, 6.0 + y), (20.0 + d * 7.8, 14.0 + y)]), ramp::PINK[2]);
            }
            solid(&mut p.s, &sh_e(20.0, 17.0 + y, 8.0, 7.0), fur_rmp, SolidOpts::default().depth(2));
            eyes(&mut p.light, &mut p.s, 20.0, 13.0 + y, hex(0xffc82a), "glow", 1);
            solid(&mut p.s, &sh_e(20.0, 19.4 + y, 2.0, 1.5), ramp::PINK, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_r(17.0, 21.0 + y, 6.0, 2.0), hex(0x4c0614));
            dots(&mut p.s, hex(0xfffaf0), &[(17.0, 21.0 + y), (17.0, 22.0 + y), (17.0, 23.0 + y), (22.0, 21.0 + y), (22.0, 22.0 + y), (22.0, 23.0 + y)]);
            for d in [-1.0, 1.0] {
                line(&mut p.s, 20.0 + d * 3.0, 34.0 + y, 20.0 + d * 3.0, 36.0 + y, fur_rmp[1]);
            }
            true
        }
        "pigeon" => {
            bird(
                p,
                f,
                BirdOpts {
                    body: ramp::IRON,
                    belly: ramp::WHITE,
                    head: ramp::IRON,
                    wing: ramp::STEEL,
                    neck: Some(hex(0x5cd8ac)),
                    eyes: hex(0xff8a1e),
                },
            );
            true
        }
        "magpie" => {
            bird(
                p,
                f,
                BirdOpts {
                    body: ramp::BLACK,
                    belly: ramp::WHITE,
                    head: ramp::BLACK,
                    wing: ramp::ROYAL,
                    neck: None,
                    eyes: hex(0xffe04a),
                },
            );
            glow(Some(&mut p.light), &mut p.back, 30.0, 31.0, 7.0, hex(0x7ae8ff), 0.8);
            crystal(&mut p.s, 30.0, 36.0, 7.0, 10.0, 0.3, ramp::ICE);
            sparkle(Some(&mut p.light), &mut p.front, 31.0, 27.0, 2 - f as i32, hex(0xbdf4ff));
            true
        }
        "wasp" => {
            let y = ff;
            for d in [-1.0, 1.0] {
                let upper = sh_l(7.0, &[(20.0 + d * 5.0, 18.0 + y), (20.0 + d * 17.0, 9.0 + y - ff * 3.0)]);
                let lower = sh_l(5.0, &[(20.0 + d * 5.0, 22.0 + y), (20.0 + d * 15.0, 23.0 + y - ff)]);
                for wing in [&upper, &lower] {
                    each(&mut p.back, wing, |l, x, yy| {
                        l.set_i(x, yy, if ((x + yy) & 1) != 0 { hex(0xe8fbff) } else { hex(0x9cd4f4) });
                    });
                }
                path(&mut p.back, hex(0x5c8cbc), &[(20.0 + d * 5.0, 18.0 + y), (20.0 + d * 16.0, 9.0 + y - ff * 3.0)]);
            }
            let abdomen = sh_u(vec![sh_c(20.0, 29.0 + y, 7.0), sh_p(&[(15.0, 32.0 + y), (25.0, 32.0 + y), (20.0, 39.0 + y)])]);
            solid(&mut p.s, &abdomen, ramp::CHEESE, SolidOpts::default().depth(2));
            for band in [26.0, 30.0, 34.0] {
                each(&mut p.s, &sh_and(abdomen.clone(), sh_r(0.0, band + y, 40.0, 2.0)), |l, x, yy| {
                    l.set_i(x, yy, if x > 23 { hex(0x0c0604) } else { hex(0x2c1a08) });
                });
            }
            dots(&mut p.s, INK, &[(19.0, 39.0 + y), (20.0, 39.0 + y), (20.0, 38.0 + y)]);
            solid(&mut p.s, &sh_e(20.0, 15.0 + y, 8.0, 7.0), ramp::CHEESE, SolidOpts::default().depth(2));
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 4.6, 14.0 + y, 3.4, 4.2), ramp::RED, SolidOpts::default());
                p.s.set(20.0 + d * 5.0 - 1.0, 12.0 + y, hex(0xffffff));
                bloom(&mut p.light, 20.0 + d * 4.6, 14.0 + y, 3.0, hex(0xff3a1c));
                path(&mut p.s, INK, &[(20.0 + d * 3.0, 8.0 + y), (20.0 + d * 5.0, 3.0 + y), (20.0 + d * 10.0, 3.0 + y)]);
                path(&mut p.s, INK, &[(20.0 + d * 2.0, 20.0 + y), (20.0 + d * 4.0, 22.0 + y), (20.0 + d, 23.0 + y)]);
            }
            true
        }
        "pterano" => {
            let y = ff;
            for d in [-1.0, 1.0] {
                let at = |x: f64, yy: f64| (20.0 + d * x, yy + y);
                let tip = ff * 3.0;
                solid(
                    &mut p.s,
                    &sh_p(&[
                        at(3.0, 23.0), at(10.0, 16.0), at(20.0, 10.0 + tip), at(17.0, 19.0),
                        at(19.0, 25.0 + tip), at(13.0, 23.0), at(13.0, 30.0), at(8.0, 27.0), at(5.0, 32.0),
                    ]),
                    ramp::CRIMSON,
                    SolidOpts::default().depth(2).no_spec(),
                );
                path(&mut p.s, ramp::ORANGE[3], &[at(3.0, 23.0), at(10.0, 16.0), at(19.0, 11.0 + tip)]);
                path(&mut p.s, ramp::CRIMSON[1], &[at(10.0, 17.0), at(13.0, 23.0)]);
                path(&mut p.s, ramp::CRIMSON[1], &[at(7.0, 20.0), at(8.0, 27.0)]);
            }
            solid(&mut p.s, &sh_e(20.0, 29.0 + y, 5.4, 7.4), ramp::ORANGE, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 31.0 + y, 2.8, 4.6), ramp::DOUGH, SolidOpts::default().no_edge().no_spec().depth(1));
            for yy in [29.0, 32.0, 34.0] {
                line(&mut p.s, 19.0, yy + y, 21.0, yy + y, ramp::DOUGH[1]);
            }
            for d in [-1.0, 1.0] {
                line(&mut p.s, 20.0 + d * 3.0, 35.0 + y, 20.0 + d * 3.0, 38.0, ramp::GOLD[2]);
                path(&mut p.s, ramp::GOLD[3], &[(20.0 + d, 39.0), (20.0 + d * 3.0, 38.0), (20.0 + d * 6.0, 39.0)]);
            }
            solid(&mut p.s, &sh_p(&[(23.0, 10.0 + y), (28.0, 3.0 + y), (37.0, 1.0 + y), (31.0, 7.0 + y), (27.0, 13.0 + y)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_e(21.0, 15.0 + y, 7.4, 6.4), ramp::ORANGE, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_p(&[(15.0, 14.0 + y), (24.0, 18.0 + y), (16.0, 24.0 + y), (4.0, 31.0 + y), (9.0, 21.0 + y)]), ramp::CHEESE, SolidOpts::default().depth(1).no_spec());
            path(&mut p.s, ramp::CHEESE[0], &[(20.0, 18.0 + y), (11.0, 24.0 + y), (5.0, 30.0 + y)]);
            eyes(&mut p.light, &mut p.s, 21.0, 11.0 + y, hex(0xfff04a), "fierce", 1);
            true
        }
        "whelp" => {
            dragon(
                p,
                f,
                DragonOpts {
                    scales: ramp::ORANGE,
                    belly: ramp::CHEESE,
                    horn: ramp::DOUGH,
                    wings: Some(ramp::RED),
                    eyes: hex(0xfff04a),
                    cracks: None,
                },
            );
            true
        }
        "wyrm" => {
            dragon(
                p,
                f,
                DragonOpts {
                    scales: [hex(0x0a060a), hex(0x2a2028), hex(0x46383e), hex(0x6c585c), hex(0xa89094)],
                    belly: ramp::FIRE,
                    horn: ramp::STONE,
                    wings: Some(ramp::LEATHER),
                    eyes: hex(0xff8a14),
                    cracks: Some(hex(0xff8a1e)),
                },
            );
            true
        }
        "scoville" => {
            for i in 0..5 {
                flame(Some(&mut p.light), &mut p.back, 4.0 + i as f64 * 8.0, 40.0, 9.0, 17.0 + ((i % 2) * 9) as f64, (f + i as u8) % 2, 0.0);
            }
            dragon(
                p,
                f,
                DragonOpts {
                    scales: ramp::RED,
                    belly: ramp::CHEESE,
                    horn: ramp::LEAF,
                    wings: Some(ramp::CRIMSON),
                    eyes: hex(0xffe62a),
                    cracks: Some(hex(0xffd23c)),
                },
            );
            true
        }
        "frost" => {
            dragon(
                p,
                f,
                DragonOpts {
                    scales: ramp::FROST,
                    belly: ramp::WHITE,
                    horn: ramp::ICE,
                    wings: Some(ramp::ICE),
                    eyes: hex(0xfff8a0),
                    cracks: Some(hex(0xe0fbff)),
                },
            );
            for i in 0..6 {
                let fi = i as f64;
                crystal(&mut p.s, 3.0 + fi * 7.0, 41.0, 5.0, 7.0 + ((i % 3) * 3) as f64, (fi - 2.5) * 0.12, ramp::ICE);
            }
            true
        }
        "hydra" => {
            let knot = ramp::DOUGH;
            for (x, y) in [(8.0, 17.0), (32.0, 17.0), (20.0, 11.0)] {
                solid(&mut p.s, &sh_l(5.0, &[(20.0, 34.0), (20.0 + (x - 20.0) * 0.25, 26.0), (x, 26.0), (x, y + 2.0)]), knot, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_e(20.0, 35.0, 11.0, 6.4), knot, SolidOpts::default().depth(2));
            for (x, y, bob) in [(8.0, 16.0, ff), (32.0, 16.0, 1.0 - ff), (20.0, 9.0, ff)] {
                solid(&mut p.s, &sh_e(x, y + bob, 6.4, 5.8), knot, SolidOpts::default().depth(2));
                path(&mut p.s, ramp::CRUST[2], &[(x - 4.0, y - 3.0 + bob), (x - 1.0, y - 5.0 + bob), (x + 3.0, y - 3.0 + bob)]);
                leaf(&mut p.s, x - 3.0, y - 4.0 + bob, 5.0, -2.2, ramp::LEAF);
                for d in [-1.0, 1.0] {
                    let ex = x + if d < 0.0 { -3.0 } else { 1.0 };
                    dots(&mut p.s, hex(0xd4ff3a), &[(ex, y - 1.0 + bob), (ex + 1.0, y - 1.0 + bob), (ex + if d < 0.0 { 1.0 } else { 0.0 }, y + bob)]);
                    dots(&mut p.s, INK, &[(ex + if d < 0.0 { 0.0 } else { 1.0 }, y - 2.0 + bob), (ex + if d < 0.0 { 1.0 } else { 0.0 }, y - 1.0 + bob)]);
                    bloom(&mut p.light, ex + 1.0, y + bob, 1.6, hex(0xa8ff2a));
                }
                fill(&mut p.s, &sh_r(x - 3.0, y + 2.0 + bob, 6.0, 2.0), hex(0x38060a));
                dots(&mut p.s, hex(0xfff6e4), &[(x - 3.0, y + 2.0 + bob), (x - 1.0, y + 2.0 + bob), (x + 2.0, y + 2.0 + bob)]);
            }
            true
        }
        "anchovy" => {
            line(&mut p.s, 33.0, 6.0, 33.0, 39.0, ramp::WOOD[2]);
            solid(&mut p.s, &sh_p(&[(33.0, 1.0), (36.0, 8.0), (30.0, 8.0)]), ramp::STEEL, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(20.0, 31.0), (11.0, 39.0 - ff), (20.0, 37.0), (28.0, 39.0 - ff), (21.0, 31.0)]), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(20.0, 5.0), (27.0, 10.0), (28.0, 20.0), (23.0, 33.0), (18.0, 33.0), (12.0, 22.0), (13.0, 10.0)]), ramp::ICE, SolidOpts::default().depth(3));
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_p(&[(20.0 + d * 7.0, 22.0), (20.0 + d * 13.0, 24.0 + ff * 2.0), (20.0 + d * 6.0, 28.0)]), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_p(&[(13.0, 9.0), (15.0, 3.0), (20.0, 2.0), (26.0, 4.0), (27.0, 10.0), (20.0, 7.0)]), ramp::GOLD, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(19.0, 3.0), (15.0, 0.0), (27.0, 0.0), (24.0, 2.0), (22.0, 4.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            face(p, 20.0, 12.0, hex(0xffe04a), 1, 5);
            for (x, y) in [(16.0, 27.0), (20.0, 28.0), (24.0, 26.0), (18.0, 30.0), (22.0, 31.0)] {
                path(&mut p.s, ramp::ICE[1], &[(x - 1.0, y - 1.0), (x, y), (x + 1.0, y - 1.0)]);
            }
            true
        }
        "turtle" => {
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 13.0, 31.0, 5.0, 3.6), ramp::LEAF, SolidOpts::default());
                solid(&mut p.s, &sh_e(20.0 + d * 8.0, 37.0, 4.0, 3.0), ramp::LEAF, SolidOpts::default());
            }
            solid(&mut p.s, &sh_cut(sh_e(20.0, 28.0, 17.0, 20.0), sh_r(0.0, 30.0, 40.0, 20.0)), ramp::CRUST, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_cut(sh_e(20.0, 27.0, 13.4, 15.6), sh_r(0.0, 28.0, 40.0, 20.0)), ramp::CHEESE, SolidOpts::default().depth(2));
            for (x, y, r) in [(13.0, 19.0, 2.6), (22.0, 16.0, 2.4), (28.0, 23.0, 2.4), (16.0, 25.0, 2.0)] {
                solid(&mut p.s, &sh_e(x, y, r, r * 0.85), ramp::SAUCE, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_e(20.0, 30.0 + ff, 7.6, 6.6), ramp::LEAF, SolidOpts::default().depth(2));
            face(p, 20.0, 26.0 + ff, hex(0xffe04a), 1, 4);
            true
        }
        "snail" => {
            let slime: Ramp = [hex(0x2c3c10), hex(0x6c8438), hex(0xa4c05c), hex(0xd0ea8c), hex(0xf4ffcc)];
            solid(&mut p.s, &sh_p(&[(4.0, 38.0), (10.0, 33.0), (13.0, 26.0), (19.0, 27.0), (20.0, 33.0), (30.0, 33.0), (38.0, 38.0), (20.0, 40.0)]), slime, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_e(26.0, 22.0, 12.4, 12.0), ramp::CREAM, SolidOpts::default().depth(3));
            path(
                &mut p.s,
                ramp::CREAM[1],
                &[
                    (26.0, 22.0), (28.0, 21.0), (29.0, 24.0), (26.0, 26.0), (22.0, 24.0), (22.0, 19.0),
                    (26.0, 16.0), (31.0, 17.0), (34.0, 22.0), (33.0, 28.0), (28.0, 31.0), (21.0, 30.0), (18.0, 27.0),
                ],
            );
            let eye_rmp: Ramp = [hex(0x7a3a02), hex(0xe0a41c), hex(0xffd83c), hex(0xfff6a0), hex(0xffffff)];
            for (x, bob) in [(9.0, ff), (18.0, 1.0 - ff)] {
                solid(&mut p.s, &sh_l(2.2, &[(x + 3.0, 30.0), (x + 1.0, 23.0), (x, 17.0 + bob)]), slime, SolidOpts::default().no_spec().depth(1));
                solid(&mut p.s, &sh_e(x, 15.0 + bob, 4.0, 4.0), eye_rmp, SolidOpts::default().depth(1));
                fill(&mut p.s, &sh_r(x - 1.0, 14.0 + bob, 2.0, 3.0), INK);
                p.s.set(x - 2.0, 13.0 + bob, hex(0xffffff));
            }
            path(&mut p.s, INK, &[(11.0, 33.0), (14.0, 32.0), (17.0, 34.0)]);
            true
        }
        "trex" => {
            solid(&mut p.s, &sh_p(&[(16.0, 19.0), (29.0, 19.0), (33.0, 28.0), (33.0, 40.0), (12.0, 40.0), (13.0, 29.0)]), ramp::ORANGE, SolidOpts::default().depth(3).no_spec());
            for (x, y) in [(12.0, 28.0), (27.0, 29.0)] {
                solid(&mut p.s, &sh_l(3.0, &[(x + 3.0, y - 1.0), (x, y + 2.0 + ff), (x + 2.0, y + 4.0 + ff)]), ramp::ORANGE, SolidOpts::default().no_spec().depth(1));
                dots(&mut p.s, hex(0xfffbe8), &[(x + 3.0, y + 5.0 + ff)]);
            }
            solid(&mut p.s, &sh_p(&[(9.0, 21.0 + ff), (27.0, 20.0 + ff), (28.0, 24.0 + ff), (20.0, 27.0 + ff), (11.0, 26.0 + ff)]), ramp::ORANGE, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_p(&[(9.0, 17.0), (27.0, 18.0), (26.0, 21.0 + ff), (10.0, 22.0 + ff)]), hex(0x4c0a08));
            solid(
                &mut p.s,
                &sh_p(&[(6.0, 15.0), (7.0, 10.0), (15.0, 7.0), (20.0, 3.0), (30.0, 4.0), (33.0, 10.0), (32.0, 20.0), (26.0, 21.0), (24.0, 17.0), (8.0, 18.0)]),
                ramp::ORANGE,
                SolidOpts::default().depth(3),
            );
            let mut x = 8;
            while x < 25 {
                let fx = x as f64;
                dots(&mut p.s, hex(0xfffaec), &[(fx, 18.0), (fx + 1.0, 18.0), (fx, 19.0)]);
                x += 3;
            }
            let mut x = 11;
            while x < 25 {
                let fx = x as f64;
                dots(&mut p.s, hex(0xfffaec), &[(fx, 21.0 + ff), (fx + 1.0, 21.0 + ff), (fx + 1.0, 20.0 + ff)]);
                x += 3;
            }
            fill(&mut p.s, &sh_e(23.5, 10.5, 3.0, 2.6), hex(0xffde2a));
            fill(&mut p.s, &sh_r(23.0, 9.0, 2.0, 4.0), INK);
            p.s.set(22.0, 9.0, hex(0xffffff));
            bloom(&mut p.light, 23.5, 10.5, 3.0, hex(0xffb42a));
            line(&mut p.s, 19.0, 5.0, 28.0, 9.0, ramp::ORANGE[0]);
            dots(&mut p.s, ramp::ORANGE[0], &[(9.0, 12.0), (10.0, 12.0)]);
            for (x, y) in [(27.0, 6.0), (30.0, 13.0), (18.0, 8.0)] {
                solid(&mut p.s, &sh_c(x, y, 1.6), ramp::SAUCE, SolidOpts::default().no_spec().depth(1));
            }
            true
        }
        "tricera" => {
            solid(&mut p.s, &sh_e(20.0, 35.0, 12.0, 7.0), ramp::DRUID, SolidOpts::default().depth(2));
            for i in 0..9 {
                let a = PI + (i as f64) / 8.0 * PI;
                solid(&mut p.s, &sh_c(20.0 + a.cos() * 14.4, 19.0 + ff + a.sin() * 13.0, 2.4), ramp::DOUGH, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_e(20.0, 18.0 + ff, 13.6, 11.6), ramp::ORANGE, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_e(20.0, 17.0 + ff, 9.0, 7.4), ramp::CRIMSON, SolidOpts::default().no_spec().depth(2));
            solid(&mut p.s, &sh_p(&[(12.0, 18.0 + ff), (28.0, 18.0 + ff), (27.0, 27.0 + ff), (23.0, 35.0 + ff), (17.0, 35.0 + ff), (13.0, 27.0 + ff)]), ramp::DRUID, SolidOpts::default().depth(2));
            for d in [-1.0, 1.0] {
                solid(
                    &mut p.s,
                    &sh_p(&[(20.0 + d * 4.0, 18.0 + ff), (20.0 + d * 9.0, 10.0 + ff), (20.0 + d * 15.0, 5.0 + ff), (20.0 + d * 11.0, 13.0 + ff), (20.0 + d * 8.0, 21.0 + ff)]),
                    ramp::WHITE,
                    SolidOpts::default().no_spec().depth(1),
                );
            }
            eyes(&mut p.light, &mut p.s, 20.0, 20.0 + ff, hex(0xffd23c), "fierce", 1);
            solid(&mut p.s, &sh_p(&[(20.0, 22.0 + ff), (23.0, 30.0 + ff), (17.0, 30.0 + ff)]), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(16.0, 31.0 + ff), (24.0, 31.0 + ff), (20.0, 38.0 + ff)]), ramp::WOOD, SolidOpts::default().no_spec().depth(1));
            true
        }
        "stego" => {
            for (x, y, k) in [(13.0, 19.0, 0.8), (18.0, 15.0, 1.0), (24.0, 13.0, 1.15), (30.0, 17.0, 1.0), (34.0, 23.0, 0.75)] {
                solid(&mut p.s, &sh_p(&[(x, y - 7.0 * k - ff), (x + 4.0 * k, y), (x, y + 4.0 * k), (x - 4.0 * k, y)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            }
            solid(&mut p.s, &sh_l(3.6, &[(30.0, 30.0), (35.0, 29.0), (37.0, 24.0 + ff)]), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            path(&mut p.s, hex(0xfff2cc), &[(36.0, 23.0 + ff), (38.0, 19.0 + ff)]);
            path(&mut p.s, hex(0xfff2cc), &[(34.0, 25.0 + ff), (39.0, 24.0 + ff)]);
            for x in [13.0, 19.0, 26.0, 31.0] {
                solid(&mut p.s, &sh_r(x - 2.0, 29.0, 4.0, 10.0), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_e(23.0, 26.0, 12.4, 8.6), ramp::TEAL, SolidOpts::default().depth(3));
            for (x, y) in [(21.0, 22.0), (27.0, 25.0), (23.0, 30.0)] {
                fill(&mut p.s, &sh_c(x, y, 1.6), ramp::TEAL[3]);
            }
            solid(&mut p.s, &sh_e(10.0, 28.0 + ff, 7.6, 6.2), ramp::TEAL, SolidOpts::default().depth(2));
            fill(&mut p.s, &sh_e(8.6, 26.0 + ff, 2.4, 2.0), hex(0xffd23c));
            fill(&mut p.s, &sh_r(8.0, 25.0 + ff, 2.0, 3.0), INK);
            line(&mut p.s, 5.0, 23.0 + ff, 12.0, 24.0 + ff, ramp::TEAL[0]);
            path(&mut p.s, INK, &[(3.0, 31.0 + ff), (7.0, 32.0 + ff), (12.0, 31.0 + ff)]);
            bloom(&mut p.light, 8.6, 26.0 + ff, 2.4, hex(0xffb42a));
            true
        }
        "shellosaur" => {
            solid(&mut p.s, &sh_l(3.4, &[(33.0, 31.0), (37.0, 34.0), (39.0, 30.0 - ff)]), ramp::LEAF, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(22.0, 25.0), (16.0, 23.0), (14.0, 17.0), (15.0, 10.0 + ff), (9.0, 10.0 + ff), (8.0, 19.0), (10.0, 28.0), (18.0, 33.0)]), ramp::LEAF, SolidOpts::default().no_spec().depth(2));
            for (x, y) in [(10.0, 17.0), (10.0, 21.0), (12.0, 25.0), (15.0, 29.0)] {
                line(&mut p.s, x, y, x + 2.0, y, ramp::DOUGH[2]);
            }
            for x in [15.0, 21.0, 28.0, 33.0] {
                solid(&mut p.s, &sh_r(x - 2.0, 31.0, 5.0, 8.0), ramp::LEAF, SolidOpts::default().no_spec().depth(1));
                dots(&mut p.s, ramp::DOUGH[3], &[(x - 1.0, 38.0), (x + 1.0, 38.0)]);
            }
            solid(&mut p.s, &sh_e(24.0, 29.0, 11.0, 6.0), ramp::LEAF, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_cut(sh_e(25.0, 29.0, 11.4, 13.0), sh_r(0.0, 30.0, 40.0, 20.0)), ramp::CRUST, SolidOpts::default().depth(3));
            for i in 0..8 {
                let fi = i as f64;
                solid(&mut p.s, &sh_c(15.4 + fi * 2.8, 29.6 + (fi / 7.0 * PI).sin() * 1.6, 1.7), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
            }
            path(&mut p.s, ramp::CRUST[1], &[(20.0, 22.0), (24.0, 19.0), (29.0, 21.0)]);
            path(&mut p.s, ramp::CRUST[1], &[(28.0, 25.0), (32.0, 23.0), (34.0, 26.0)]);
            for (x, y) in [(20.0, 25.0), (26.0, 23.0), (31.0, 20.0)] {
                solid(&mut p.s, &sh_c(x, y, 1.6), ramp::SAUCE, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_u(vec![sh_e(13.0, 8.0 + ff, 6.4, 5.6), sh_e(7.0, 10.4 + ff, 5.0, 3.6)]), ramp::LEAF, SolidOpts::default().depth(2));
            fill(&mut p.s, &sh_r(11.0, 5.0 + ff, 4.0, 4.0), INK);
            fill(&mut p.s, &sh_r(12.0, 6.0 + ff, 2.0, 2.0), hex(0xffe23c));
            p.s.set(12.0, 6.0 + ff, hex(0xffffff));
            line(&mut p.s, 9.0, 4.0 + ff, 15.0, 4.0 + ff, ramp::LEAF[0]);
            dots(&mut p.s, INK, &[(4.0, 9.0 + ff)]);
            path(&mut p.s, INK, &[(3.0, 12.0 + ff), (8.0, 13.0 + ff), (13.0, 11.0 + ff)]);
            dots(&mut p.s, hex(0xfffaf0), &[(5.0, 13.0 + ff), (8.0, 14.0 + ff)]);
            bloom(&mut p.light, 13.0, 7.0 + ff, 2.6, hex(0xffb42a));
            true
        }
        "gorgonzilla" => {
            let hide: Ramp = [hex(0x262c1c), hex(0x7c8064), hex(0xc4c6a4), hex(0xe8e8cc), hex(0xffffee)];
            for i in 0..5 {
                let fi = i as f64;
                crystal(&mut p.s, 28.0 + (fi * 0.9).sin() * 4.0, 11.0 + fi * 6.4, 5.0, 9.0 - fi * 0.5, 0.6 + fi * 0.24, ramp::TEAL);
            }
            solid(&mut p.s, &sh_p(&[(13.0, 18.0), (26.0, 18.0), (32.0, 28.0), (33.0, 40.0), (8.0, 40.0), (9.0, 28.0)]), hide, SolidOpts::default().depth(3).no_spec());
            for d in [-1.0, 1.0] {
                let dy = if d > 0.0 { ff } else { -ff };
                solid(&mut p.s, &sh_l(3.6, &[(20.0 + d * 8.0, 25.0), (20.0 + d * 12.0, 29.0 + dy), (20.0 + d * 10.0, 32.0 + dy)]), hide, SolidOpts::default().no_spec().depth(1));
            }
            for (x, y, r) in [(13.0, 31.0, 2.0), (25.0, 28.0, 2.4), (27.0, 36.0, 1.8), (17.0, 36.0, 2.2)] {
                solid(&mut p.s, &sh_e(x, y, r, r * 0.8), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_u(vec![sh_e(20.0, 13.0 + ff, 10.0, 8.4), sh_r(12.0, 14.0 + ff, 16.0, 8.0)]), hide, SolidOpts::default().depth(2));
            for (x, y) in [(13.0, 8.0), (27.0, 9.0)] {
                solid(&mut p.s, &sh_e(x, y + ff, 2.0, 1.6), ramp::TEAL, SolidOpts::default().no_spec().depth(1));
            }
            face(p, 20.0, 10.0 + ff, hex(0x5ffcff), 2, 6);
            glow(Some(&mut p.light), &mut p.front, 20.0, 25.0 + ff, 5.0, hex(0x5ffcff), 0.6);
            true
        }
        "tomato" => {
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 6.0, 37.0, 4.0, 2.6), ramp::LEAF, SolidOpts::default());
                solid(&mut p.s, &sh_e(20.0 + d * 15.0, 26.0 + if d > 0.0 { ff } else { -ff }, 3.4, 3.2), ramp::RED, SolidOpts::default());
            }
            solid(&mut p.s, &sh_e(20.0, 24.0 + ff, 13.6, 12.4), ramp::RED, SolidOpts::default().depth(4));
            line(&mut p.s, 20.0, 11.0 + ff, 22.0, 5.0 + ff, ramp::LEAF[1]);
            for i in 0..6 {
                leaf(&mut p.s, 20.0, 12.0 + ff, 8.0, -FRAC_PI_2 + (i as f64 - 2.5) * 0.68, ramp::LEAF);
            }
            fill(&mut p.s, &sh_l(1.6, &[(11.0, 20.0 + ff), (13.0, 16.0 + ff)]), ramp::RED[4]);
            face(p, 20.0, 20.0 + ff, hex(0xfff04a), 2, 7);
            true
        }
        "pineapple" => {
            for i in 0..7 {
                let fi = i as f64;
                leaf(&mut p.s, 20.0, 17.0 + ff, 17.0 - (fi - 3.0).abs() * 1.4, -FRAC_PI_2 + (fi - 3.0) * 0.42, ramp::LEAF);
            }
            let body = sh_e(20.0, 27.0 + ff, 10.4, 12.6);
            solid(&mut p.s, &body, ramp::CHEESE, SolidOpts::default().depth(3));
            let fi_i = f as i32;
            each(&mut p.s, &body, |l, x, y| {
                if (x + y - fi_i) % 6 == 0 || (x - y + fi_i + 60) % 6 == 0 {
                    l.set_i(x, y, if x > 24 { ramp::CHEESE[0] } else { ramp::CHEESE[1] });
                }
            });
            solid(&mut p.s, &sh_e(20.0, 26.0 + ff, 8.0, 7.6), ramp::CHEESE, SolidOpts::default().no_edge().no_spec().depth(1));
            face(p, 20.0, 22.0 + ff, hex(0xff8a1e), 1, 5);
            fill(&mut p.s, &sh_cut(sh_c(24.0, 23.6 + ff, 4.0), sh_c(24.0, 23.6 + ff, 2.8)), ramp::GOLD[3]);
            path(&mut p.s, ramp::GOLD[3], &[(27.0, 26.0 + ff), (29.0, 31.0 + ff), (28.0, 35.0 + ff)]);
            solid(
                &mut p.s,
                &sh_p(&[(15.0, 15.0 + ff), (14.0, 9.0 + ff), (17.0, 12.0 + ff), (20.0, 8.0 + ff), (23.0, 12.0 + ff), (26.0, 9.0 + ff), (25.0, 15.0 + ff)]),
                ramp::GOLD,
                SolidOpts::default().depth(1).no_spec(),
            );
            dots(&mut p.s, hex(0xff4a5a), &[(19.0, 13.0 + ff), (20.0, 13.0 + ff)]);
            true
        }
        "wheel" => {
            streaks(&mut p.back, hex(0xffe696), &[(12.0, 0.0 - ff, 6.0), (20.0, 0.0, 4.0 + ff), (29.0, 1.0 - ff, 7.0)]);
            let bite = sh_p(&[(22.0, 21.0), (30.0, 2.0), (40.0, 12.0)]);
            solid(&mut p.s, &sh_cut(sh_e(23.0, 22.0, 14.6, 15.0), bite.clone()), ramp::CRUST, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_cut(sh_e(21.0, 21.0, 14.0, 14.6), bite), ramp::CHEESE, SolidOpts::default().depth(4));
            path(&mut p.s, ramp::CHEESE[4], &[(22.0, 20.0), (28.0, 8.0)]);
            path(&mut p.s, ramp::CHEESE[0], &[(22.0, 22.0), (34.0, 14.0)]);
            for (x, y, r) in [(12.0, 13.0, 2.8), (19.0, 9.0, 1.6), (32.0, 25.0, 2.8), (11.0, 29.0, 2.4), (23.0, 33.0, 1.8), (30.0, 32.0, 1.4)] {
                fill(&mut p.s, &sh_c(x + ff * 0.5, y, r), ramp::CHEESE[0]);
                fill(&mut p.s, &sh_c(x + ff * 0.5 + 0.5, y + 0.6, r - 0.7), ramp::CHEESE[1]);
                p.s.set(x + r * 0.5, y + r * 0.8, ramp::CHEESE[3]);
            }
            face(p, 20.0, 18.0, hex(0xfff04a), 2, 7);
            for (x, y) in [(35.0, 5.0), (38.0, 9.0 + ff)] {
                solid(&mut p.s, &sh_r(x - 1.0, y - 1.0, 3.0, 3.0), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            }
            true
        }
        "brioche" => {
            solid(&mut p.s, &sh_p(&[(10.0, 29.0), (30.0, 29.0), (35.0, 40.0), (5.0, 40.0)]), ramp::VIOLET, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_e(20.0, 23.0 + ff, 12.4, 10.0), ramp::CRUST, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_e(20.0, 13.0 + ff, 7.6, 6.0), ramp::CRUST, SolidOpts::default().depth(2));
            path(&mut p.s, ramp::CRUST[4], &[(16.0, 11.0 + ff), (19.0, 9.0 + ff), (23.0, 11.0 + ff)]);
            eyes(&mut p.light, &mut p.s, 20.0, 19.0 + ff, hex(0x7ad8ff), "cute", 3);
            for d in [-1.0, 1.0] {
                let adj = if d > 0.0 { 1.0 } else { 0.0 };
                path(&mut p.s, INK, &[(20.0 + d * 6.0 - adj, 19.0 + ff), (20.0 + d * 9.0 - adj, 17.0 + ff)]);
                fill(&mut p.s, &sh_r(20.0 + d * 8.0 - 1.0, 25.0 + ff, 3.0, 2.0), hex(0xf4807c));
            }
            stamp(&mut p.s, &[".rr..rr.", "rrrrrrrr", ".rrrrrr.", "...rr..."], &[(b'r', hex(0xd4204c))], 16.0, 25.0 + ff, false);
            dots(&mut p.s, hex(0xff8a9c), &[(17.0, 26.0 + ff), (22.0, 26.0 + ff)]);
            crown(&mut p.s, 20.0, 16.0 + ff);
            for i in -3..=3 {
                let fi = i as f64;
                solid(&mut p.s, &sh_c(20.0 + fi * 3.6, 33.0 - fi.abs() * 0.5, 1.8), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
            }
            true
        }
        "yeastbeast" => {
            blob(
                &mut p.s,
                f,
                ramp::DOUGH,
                &[
                    (4.0, 38.0), (5.0, 29.0), (9.0, 25.0), (7.0, 16.0), (13.0, 9.0), (20.0, 11.0), (28.0, 7.0), (35.0, 15.0),
                    (33.0, 23.0), (38.0, 30.0), (35.0, 39.0), (29.0, 35.0), (25.0, 40.0), (20.0, 36.0), (14.0, 40.0), (10.0, 35.0),
                ],
            );
            for (x, y, r) in [(11.0, 15.0, 2.6), (30.0, 12.0, 2.0), (32.0, 28.0, 2.4), (8.0, 31.0, 1.8), (21.0, 11.0, 1.4)] {
                solid(&mut p.s, &sh_c(x, y + ff, r), ramp::DOUGH, SolidOpts::default().depth(1));
            }
            fill(&mut p.s, &sh_p(&[(12.0, 25.0), (28.0, 25.0), (25.0, 33.0), (15.0, 33.0)]), hex(0x3c0e08));
            let mut x = 13;
            while x < 27 {
                let fx = x as f64;
                dots(&mut p.s, hex(0xfff8dc), &[(fx, 25.0), (fx + 1.0, 25.0), (fx, 26.0), (fx + 1.0, 32.0), (fx + 1.0, 31.0)]);
                x += 3;
            }
            let eye_rmp: Ramp = [hex(0x26380a), hex(0x74b41c), hex(0xc4f43a), hex(0xeaff9a), hex(0xffffff)];
            for (x, y, r) in [(14.0, 18.0, 3.6), (25.0, 17.0, 4.4), (31.0, 21.0, 2.0)] {
                solid(&mut p.s, &sh_c(x, y + ff, r), eye_rmp, SolidOpts::default().depth(1).no_spec());
                fill(&mut p.s, &sh_r(x - 1.0, y - 1.0 + ff, 2.0, (js_round(r * 0.8)).max(2) as f64), INK);
                p.s.set(x - 2.0, y - 1.0 + ff, hex(0xffffff));
                bloom(&mut p.light, x, y + ff, r, hex(0x8cff1a));
            }
            line(&mut p.s, 10.0, 13.0 + ff, 17.0, 14.0 + ff, ramp::DOUGH[0]);
            line(&mut p.s, 29.0, 11.0 + ff, 22.0, 13.0 + ff, ramp::DOUGH[0]);
            true
        }
        "deepdish" => {
            for x in [10.0, 30.0] {
                solid(&mut p.s, &sh_e(x, 37.0, 4.6, 3.0), ramp::BLACK, SolidOpts::default());
            }
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 17.0, 20.0 + ff, 3.6, 3.0), ramp::STEEL, SolidOpts::default());
            }
            solid(&mut p.s, &sh_p(&[(4.0, 17.0 + ff), (36.0, 17.0 + ff), (33.0, 34.0 + ff), (27.0, 36.0 + ff), (13.0, 36.0 + ff), (7.0, 34.0 + ff)]), ramp::STEEL, SolidOpts::default().depth(3).no_spec());
            solid(&mut p.s, &sh_e(20.0, 17.0 + ff, 16.0, 5.0), ramp::STEEL, SolidOpts::default().depth(1));
            pizza(&mut p.s, 20.0, 16.0 + ff, 13.6, 0.28);
            solid(&mut p.s, &sh_r(9.0, 23.0 + ff, 22.0, 6.0), ramp::BLACK, SolidOpts::default().no_spec().depth(1));
            for (x, d) in [(12.0, 1.0), (23.0, -1.0)] {
                fill(
                    &mut p.s,
                    &sh_p(&[
                        (x, 24.0 + ff + if d < 0.0 { 1.0 } else { -0.2 }),
                        (x + 5.0, 24.0 + ff + if d > 0.0 { 1.0 } else { -0.2 }),
                        (x + 4.0, 27.0 + ff),
                        (x + 1.0, 27.0 + ff),
                    ]),
                    hex(0xffe9a0),
                );
                bloom(&mut p.light, x + 2.5, 26.0 + ff, 4.0, hex(0xff8a14));
            }
            path(&mut p.s, hex(0xff7a14), &[(14.0, 31.0 + ff), (17.0, 30.0 + ff), (20.0, 32.0 + ff), (23.0, 30.0 + ff), (26.0, 31.0 + ff)]);
            for i in 0..6 {
                p.s.set(9.0 + i as f64 * 4.4, 33.0 + ff, ramp::STEEL[4]);
            }
            steam(&mut p.front, 17.0, 11.0, f);
            true
        }
        "cardinal_calzone" => {
            solid(&mut p.s, &sh_p(&[(12.0, 27.0), (28.0, 27.0), (34.0, 40.0), (6.0, 40.0)]), ramp::RED, SolidOpts::default().depth(2).no_spec());
            fill(&mut p.s, &sh_r(19.0, 28.0, 2.0, 12.0), ramp::GOLD[2]);
            line(&mut p.s, 35.0, 14.0, 35.0, 39.0, ramp::GOLD[2]);
            fill(&mut p.s, &sh_cut(sh_cut(sh_c(33.0, 12.0, 4.0), sh_c(33.0, 12.0, 2.0)), sh_r(28.0, 12.0, 4.0, 8.0)), ramp::GOLD[3]);
            solid(&mut p.s, &sh_cut(sh_e(20.0, 25.0 + ff, 13.6, 13.0), sh_r(0.0, 27.0 + ff, 40.0, 20.0)), ramp::CRUST, SolidOpts::default().depth(3));
            for i in 0..9 {
                let fi = i as f64;
                solid(&mut p.s, &sh_c(8.4 + fi * 2.9, 27.0 + ff + (fi / 8.0 * PI).sin() * 2.0, 1.8), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
            }
            face(p, 20.0, 17.0 + ff, hex(0xffd23c), 2, 6);
            solid(&mut p.s, &sh_p(&[(12.0, 13.0 + ff), (14.0, 6.0 + ff), (20.0, 1.0 + ff), (26.0, 6.0 + ff), (28.0, 13.0 + ff), (20.0, 11.0 + ff)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.4, &[(11.0, 13.0 + ff), (20.0, 11.0 + ff), (29.0, 13.0 + ff)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_u(vec![sh_r(19.0, 3.0 + ff, 2.0, 7.0), sh_r(17.0, 5.0 + ff, 6.0, 1.0)]), ramp::GOLD[3]);
            true
        }
        "towerofpizza" => {
            for i in 0..5 {
                let fi = i as f64;
                let y = 33.0 - fi * 6.0;
                let w = 11.0 - fi * 0.8;
                let x = 20.0 + fi * 1.2 + if i > 2 { ff } else { 0.0 };
                solid(&mut p.s, &sh_r(x - w, y, w * 2.0, 6.0), ramp::CREAM, SolidOpts::default().depth(2).no_spec());
                for j in -2..=2 {
                    let fj = j as f64;
                    fill(&mut p.s, &sh_u(vec![sh_r(x + fj * w * 0.38 - 1.0, y + 2.0, 2.0, 4.0), sh_r(x + fj * w * 0.38 - 1.0, y + 1.4, 1.0, 1.0)]), ramp::LEATHER[1]);
                }
                solid(&mut p.s, &sh_l(2.2, &[(x - w - 1.0, y), (x + w + 1.0, y)]), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
            }
            pizza(&mut p.s, 25.6 + ff, 7.0, 8.4, 0.34);
            line(&mut p.s, 26.0 + ff, 6.0, 26.0 + ff, 0.0, ramp::WOOD[1]);
            fill(&mut p.s, &sh_p(&[(27.0 + ff, 0.0), (34.0 + ff, 2.0), (27.0 + ff, 4.0)]), ramp::RED[2]);
            solid(&mut p.s, &sh_e(22.0, 23.0, 7.4, 6.4), ramp::CREAM, SolidOpts::default().no_spec().depth(1));
            face(p, 22.0, 19.0, hex(0xff9a2a), 1, 4);
            true
        }
        "vesuvioli" => {
            for i in -2..=2 {
                let fi = i as f64;
                flame(Some(&mut p.light), &mut p.back, 20.0 + fi * 3.4, 15.0, 6.0, 15.0 - fi.abs() * 3.0, ((f as i32 + i + 4) % 2) as u8, 0.0);
            }
            solid(&mut p.s, &sh_p(&[(2.0, 37.0), (14.0, 13.0), (26.0, 13.0), (38.0, 37.0)]), ramp::DRUID, SolidOpts::default().depth(3).no_spec());
            for i in 0..12 {
                let fi = i as f64;
                solid(&mut p.s, &sh_e(3.4 + fi * 3.0, 37.0 + (fi / 11.0 * PI).sin() * 1.4, 2.0, 1.8), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
            }
            fill(
                &mut p.s,
                &sh_p(&[
                    (14.0, 13.0), (26.0, 13.0), (28.0, 17.0), (26.0, 22.0 + ff), (24.0, 17.0), (21.0, 17.0),
                    (20.0, 24.0 - ff), (18.0, 18.0), (15.0, 18.0), (14.0, 21.0 + ff), (12.0, 17.0),
                ]),
                ramp::FIRE[2],
            );
            fill(&mut p.s, &sh_r(14.0, 13.0, 12.0, 3.0), ramp::FIRE[3]);
            line(&mut p.s, 15.0, 13.0, 24.0, 13.0, ramp::FIRE[4]);
            bloom(&mut p.light, 20.0, 15.0, 8.0, hex(0xff7a14));
            face(p, 20.0, 24.0, hex(0xffb42a), 2, 7);
            true
        }
        "kraken" => {
            let skin: Ramp = [hex(0x3c0828), hex(0x942458), hex(0xd44c88), hex(0xf888b4), hex(0xffd4e4)];
            for pts in [
                [(15.0, 25.0), (6.0, 27.0), (3.0, 21.0 - ff), (6.0, 16.0 - ff)],
                [(25.0, 25.0), (34.0, 28.0), (37.0, 22.0 + ff), (34.0, 17.0 + ff)],
                [(16.0, 28.0), (9.0, 32.0), (4.0, 31.0), (3.0, 38.0)],
                [(24.0, 28.0), (31.0, 33.0), (36.0, 32.0), (37.0, 39.0)],
                [(18.0, 29.0), (16.0, 34.0 + ff), (11.0, 36.0), (12.0, 40.0)],
                [(22.0, 29.0), (24.0, 35.0 - ff), (29.0, 37.0), (27.0, 40.0)],
            ] {
                tentacle(&mut p.s, skin, &pts);
            }
            for (x, y) in [(4.0, 20.0), (35.0, 21.0), (7.0, 32.0), (33.0, 33.0), (14.0, 36.0), (26.0, 36.0)] {
                p.s.set(x, y, skin[4]);
            }
            solid(
                &mut p.s,
                &sh_p(&[(11.0, 25.0), (9.0, 15.0), (13.0, 6.0 + ff), (20.0, 4.0 + ff), (27.0, 6.0 + ff), (31.0, 15.0), (29.0, 25.0), (20.0, 29.0)]),
                skin,
                SolidOpts::default().depth(4),
            );
            for (x, y) in [(14.0, 10.0), (25.0, 8.0), (27.0, 13.0)] {
                fill(&mut p.s, &sh_c(x, y + ff, 1.6), skin[3]);
            }
            eyes(&mut p.light, &mut p.s, 20.0, 17.0 + ff, hex(0xffe04a), "glow", 2);
            line(&mut p.s, 12.0, 13.0 + ff, 18.0, 17.0 + ff, skin[0]);
            line(&mut p.s, 27.0, 13.0 + ff, 21.0, 17.0 + ff, skin[0]);
            solid(&mut p.s, &sh_p(&[(17.0, 23.0 + ff), (23.0, 23.0 + ff), (20.0, 28.0 + ff)]), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            true
        }
        "mothzarella" => {
            for d in [-1.0, 1.0] {
                let at = |x: f64, y: f64| (20.0 + d * x, y);
                solid(
                    &mut p.s,
                    &sh_p(&[at(2.0, 18.0), at(8.0, 7.0 - ff * 2.0), at(16.0, 4.0 - ff * 2.0), at(19.0, 9.0 - ff), at(16.0, 18.0), at(10.0, 22.0), at(3.0, 23.0)]),
                    ramp::CHEESE,
                    SolidOpts::default().depth(2).no_spec(),
                );
                solid(
                    &mut p.s,
                    &sh_p(&[at(3.0, 23.0), at(13.0, 24.0), at(16.0, 31.0 + ff), at(12.0, 36.0 + ff), at(9.0, 32.0), at(6.0, 37.0 + ff), at(2.0, 29.0)]),
                    ramp::DOUGH,
                    SolidOpts::default().depth(2).no_spec(),
                );
                solid(&mut p.s, &sh_c(20.0 + d * 11.4, 12.0 - ff, 3.4), ramp::SAUCE, SolidOpts::default());
                fill(&mut p.s, &sh_c(20.0 + d * 11.4, 12.0 - ff, 1.4), ramp::CHEESE[4]);
                solid(&mut p.s, &sh_c(20.0 + d * 8.4, 29.0, 2.4), ramp::SAUCE, SolidOpts::default().no_spec());
                path(&mut p.s, ramp::WOOD[2], &[at(2.0, 12.0), at(5.0, 4.0), at(10.0, 2.0)]);
                dots(&mut p.s, ramp::WOOD[3], &[at(5.0, 2.0), at(8.0, 4.0), at(3.0, 6.0)]);
            }
            solid(&mut p.s, &sh_e(20.0, 28.0, 3.8, 8.4), ramp::DOUGH, SolidOpts::default().depth(1).no_spec());
            for y in [26.0, 30.0, 33.0] {
                line(&mut p.s, 18.0, y, 21.0, y, ramp::DOUGH[1]);
            }
            solid(&mut p.s, &sh_e(20.0, 17.0, 6.0, 5.4), ramp::CREAM, SolidOpts::default().depth(2));
            eyes(&mut p.light, &mut p.s, 20.0, 15.0, hex(0xff6a2a), "glow", 0);
            solid(&mut p.s, &sh_l(2.6, &[(15.0, 22.0), (20.0, 23.0), (25.0, 22.0)]), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
            true
        }
        "inspector" => {
            solid(&mut p.s, &sh_p(&[(13.0, 24.0), (27.0, 24.0), (34.0, 40.0), (6.0, 40.0)]), ramp::BLACK, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_p(&[(16.0, 24.0), (24.0, 24.0), (20.0, 31.0)]), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(19.0, 26.0), (21.0, 26.0), (22.0, 33.0), (20.0, 36.0), (18.0, 33.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_e(20.0, 17.0 + ff, 8.0, 8.4), ramp::SKIN, SolidOpts::default().depth(2));
            for d in [-1.0, 1.0] {
                let x = 20.0 + d * 4.0;
                fill(&mut p.s, &sh_c(x, 15.5 + ff, 3.4), INK);
                fill(&mut p.s, &sh_c(x, 15.5 + ff, 2.2), hex(0xbfeaff));
                fill(&mut p.s, &sh_r(x - 1.0, 15.0 + ff, 2.0, 2.0), INK);
                p.s.set(x - 2.0, 14.0 + ff, hex(0xffffff));
                line(&mut p.s, 20.0 + d * 7.0, 11.0 + ff, 20.0 + d * 2.0, 12.0 + ff, ramp::WOOD[0]);
            }
            solid(
                &mut p.s,
                &sh_p(&[(13.0, 21.0 + ff), (17.0, 19.0 + ff), (20.0, 21.0 + ff), (23.0, 19.0 + ff), (27.0, 21.0 + ff), (23.0, 23.0 + ff), (20.0, 22.0 + ff), (17.0, 23.0 + ff)]),
                ramp::WOOD,
                SolidOpts::default().no_spec().depth(1),
            );
            line(&mut p.s, 18.0, 25.0 + ff, 21.0, 25.0 + ff, ramp::SKIN[0]);
            solid(&mut p.s, &sh_cut(sh_e(20.0, 10.0 + ff, 8.0, 8.0), sh_r(0.0, 10.0 + ff, 40.0, 12.0)), ramp::BLACK, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_l(2.6, &[(9.0, 10.0 + ff), (31.0, 10.0 + ff)]), ramp::BLACK, SolidOpts::default().no_spec().depth(1));
            line(&mut p.s, 13.0, 8.0 + ff, 26.0, 8.0 + ff, ramp::RED[2]);
            solid(&mut p.s, &sh_r(24.0, 27.0, 12.0, 13.0), ramp::WOOD, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_r(26.0, 29.0, 8.0, 10.0), ramp::WHITE[3]);
            for y in [31.0, 33.0, 35.0] {
                line(&mut p.s, 27.0, y, 32.0, y, ramp::WHITE[0]);
            }
            path(&mut p.s, ramp::RED[2], &[(28.0, 36.0), (29.0, 38.0), (33.0, 34.0)]);
            fill(&mut p.s, &sh_r(28.0, 26.0, 4.0, 3.0), ramp::STEEL[3]);
            true
        }
        "phantom" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 22.0, 19.0, hex(0x8ac8ff), 0.65);
            let y = ff;
            solid(
                &mut p.s,
                &sh_p(&[
                    (10.0, 20.0 + y), (11.0, 13.0 + y), (15.0, 10.0 + y), (25.0, 10.0 + y), (29.0, 13.0 + y), (30.0, 20.0 + y),
                    (32.0, 36.0 + y), (28.0, 33.0 + y), (26.0, 39.0), (22.0, 34.0 + y), (19.0, 40.0), (16.0, 34.0 + y), (12.0, 38.0), (8.0, 35.0 + y),
                ]),
                ramp::ICE,
                SolidOpts::default().depth(4).no_spec(),
            );
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_l(3.2, &[(20.0 + d * 9.0, 24.0 + y), (20.0 + d * 14.0, 24.0 - y), (20.0 + d * 14.0, 29.0 - y)]), ramp::ICE, SolidOpts::default().no_spec().depth(1));
                fill(&mut p.s, &sh_e(20.0 + d * 4.0, 19.0 + y, 2.8, 3.4), hex(0x0c1236));
                fill(&mut p.s, &sh_r(20.0 + d * 4.0 - 1.0, 19.0 + y, 2.0, 2.0), hex(0xccffff));
                bloom(&mut p.light, 20.0 + d * 4.0, 20.0 + y, 4.0, hex(0x3ce4ff));
            }
            fill(&mut p.s, &sh_e(20.0, 27.0 + y, 2.6, 3.2), hex(0x0c1236));
            toque(&mut p.s, 20.0, 17.0 + y);
            true
        }
        "mothership" => {
            each(&mut p.back, &sh_p(&[(15.0, 25.0), (25.0, 25.0), (34.0, 40.0), (6.0, 40.0)]), |l, x, y| {
                if bayer(x, y + (f as i32) * 2) < 0.62 {
                    l.set_i(x, y, if y > 33 { hex(0x6cd46c) } else { hex(0xc4ffa8) });
                }
            });
            bloom(&mut p.light, 20.0, 33.0, 7.0, hex(0x4aff6a));
            solid(&mut p.s, &sh_cut(sh_e(20.0, 18.0 + ff, 9.0, 10.0), sh_r(0.0, 20.0 + ff, 40.0, 20.0)), ramp::TEAL, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_e(20.0, 17.0 + ff, 4.0, 4.4), ramp::LEAF, SolidOpts::default().no_spec().depth(1));
            for d in [-1.0, 1.0] {
                fill(&mut p.s, &sh_r(20.0 + if d < 0.0 { -3.0 } else { 1.0 }, 15.0 + ff, 2.0, 3.0), INK);
            }
            path(&mut p.s, hex(0xffffff), &[(13.0, 15.0 + ff), (15.0, 11.0 + ff), (18.0, 10.0 + ff)]);
            solid(&mut p.s, &sh_e(20.0, 24.0 + ff, 17.0, 6.0), ramp::STEEL, SolidOpts::default().depth(2));
            pizza(&mut p.s, 20.0, 22.0 + ff, 11.0, 0.26);
            for i in 0..7 {
                let fi = i as f64;
                let x = 7.0 + fi * 4.4;
                let y = 25.0 + ff + (fi / 6.0 * PI).sin() * 2.6;
                let on = (i + f as usize) % 2 != 0;
                fill(&mut p.s, &sh_r(x, y, 2.0, 2.0), if on { hex(0xffffff) } else { hex(0xff7a4a) });
                bloom(&mut p.light, x + 1.0, y + 1.0, 2.0, if on { hex(0x8aff6a) } else { hex(0xff6a3a) });
            }
            leaf(&mut p.s, 8.0, 34.0 - ff, 4.0, -0.8, ramp::LEAF);
            leaf(&mut p.s, 29.0, 37.0 - ff, 4.0, 1.2, ramp::LEAF);
            true
        }
        "ganondough_avatar" => {
            let skin: Ramp = [hex(0x201c0c), hex(0x56502c), hex(0x847c4c), hex(0xb0a870), hex(0xe0d8a0)];
            for i in 0..7 {
                let fi = i as f64;
                flame(Some(&mut p.light), &mut p.back, 8.0 + fi * 4.0, 22.0 + (fi - 3.0).abs() * 2.0, 6.0, 19.0 - (fi - 3.0).abs() * 3.0, (f + i as u8) % 2, 0.0);
            }
            solid(&mut p.s, &sh_p(&[(8.0, 28.0), (14.0, 24.0), (26.0, 24.0), (32.0, 28.0), (36.0, 40.0), (4.0, 40.0)]), ramp::VAMP, SolidOpts::default().depth(3).no_spec());
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 12.0, 29.0, 6.0, 4.6), ramp::VIOLET, SolidOpts::default().depth(2));
                for (dx, dy) in [(10.0, 26.0), (15.0, 27.0)] {
                    solid(&mut p.s, &sh_p(&[(20.0 + d * (dx - 2.0), dy + 1.0), (20.0 + d * (dx + 2.0), dy - 5.0), (20.0 + d * (dx + 2.0), dy + 2.0)]), ramp::GOLD, SolidOpts::default().no_spec().depth(1));
                }
            }
            solid(&mut p.s, &sh_p(&[(13.0, 12.0 + ff), (27.0, 12.0 + ff), (28.0, 19.0 + ff), (24.0, 26.0 + ff), (16.0, 26.0 + ff), (12.0, 19.0 + ff)]), skin, SolidOpts::default().depth(2));
            solid(
                &mut p.s,
                &sh_p(&[(12.0, 15.0 + ff), (13.0, 8.0 + ff), (17.0, 6.0 + ff), (20.0, 10.0 + ff), (23.0, 6.0 + ff), (27.0, 8.0 + ff), (28.0, 15.0 + ff), (24.0, 11.0 + ff), (20.0, 14.0 + ff), (16.0, 11.0 + ff)]),
                ramp::ORANGE,
                SolidOpts::default().no_spec().depth(1),
            );
            for d in [-1.0, 1.0] {
                solid(
                    &mut p.s,
                    &sh_p(&[(20.0 + d * 6.0, 10.0 + ff), (20.0 + d * 11.0, 8.0 + ff), (20.0 + d * 13.0, 1.0 + ff), (20.0 + d * 16.0, 8.0 + ff), (20.0 + d * 13.0, 14.0 + ff), (20.0 + d * 8.0, 15.0 + ff)]),
                    ramp::DOUGH,
                    SolidOpts::default().no_spec().depth(1),
                );
            }
            eyes(&mut p.light, &mut p.s, 20.0, 15.0 + ff, hex(0xffd22a), "glow", 1);
            fill(&mut p.s, &sh_r(16.0, 22.0 + ff, 8.0, 2.0), hex(0x240604));
            dots(&mut p.s, hex(0xfff4d8), &[(16.0, 23.0 + ff), (16.0, 22.0 + ff), (23.0, 22.0 + ff), (23.0, 23.0 + ff)]);
            solid(&mut p.s, &sh_p(&[(20.0, 9.0 + ff), (22.0, 12.0 + ff), (20.0, 15.0 + ff), (18.0, 12.0 + ff)]), ramp::FIRE, SolidOpts::default().no_spec().depth(1));
            bloom(&mut p.light, 20.0, 12.0 + ff, 3.0, hex(0xffb42a));
            solid(&mut p.s, &sh_c(20.0, 33.0, 4.4), ramp::GOLD, SolidOpts::default());
            solid(&mut p.s, &sh_c(20.0, 33.0, 2.4), ramp::MAGIC, SolidOpts::default().no_spec());
            bloom(&mut p.light, 20.0, 33.0, 5.0, hex(0xff4ac8));
            true
        }

        // --- Rival pizzerias (5 act bosses) ---
        "greasy_gus" => {
            solid(&mut p.s, &sh_p(&[(9.0, 26.0), (31.0, 26.0), (36.0, 40.0), (4.0, 40.0)]), ramp::WHITE, SolidOpts::default().depth(3).no_spec());
            for (x, y, r) in [(13.0, 33.0, 2.6), (25.0, 36.0, 3.0), (27.0, 30.0, 1.6)] {
                solid(&mut p.s, &sh_e(x, y, r, r * 0.8), ramp::DRUID, SolidOpts::default().no_edge().no_spec().depth(1));
            }
            path(&mut p.s, ramp::WHITE[1], &[(16.0, 26.0), (20.0, 31.0), (24.0, 26.0)]);
            solid(&mut p.s, &sh_e(20.0, 17.0 + ff, 10.5, 10.0), ramp::SKIN, SolidOpts::default().depth(3));
            solid(
                &mut p.s,
                &sh_p(&[(9.0, 13.0 + ff), (11.0, 6.0 + ff), (18.0, 4.0 + ff), (27.0, 5.0 + ff), (31.0, 11.0 + ff), (31.0, 14.0 + ff), (24.0, 9.0 + ff), (16.0, 11.0 + ff), (13.0, 9.0 + ff)]),
                ramp::BLACK,
                SolidOpts::default().depth(2).no_spec(),
            );
            path(&mut p.s, hex(0x9aa4bc), &[(14.0, 7.0 + ff), (20.0, 5.0 + ff), (26.0, 7.0 + ff)]);
            for d in [-1.0, 1.0] {
                line(&mut p.s, 20.0 + d * 7.0, 12.0 + ff, 20.0 + d * 2.0, 14.0 + ff, ramp::WOOD[0]);
            }
            eyes(&mut p.light, &mut p.s, 20.0, 15.0 + ff, hex(0xffb42a), "fierce", 1);
            solid(&mut p.s, &sh_e(20.0, 20.0 + ff, 2.6, 2.0), ramp::PINK, SolidOpts::default().no_spec().depth(1));
            solid(
                &mut p.s,
                &sh_p(&[(13.0, 23.0 + ff), (17.0, 21.0 + ff), (20.0, 23.0 + ff), (23.0, 21.0 + ff), (27.0, 23.0 + ff), (23.0, 24.0 + ff), (17.0, 24.0 + ff)]),
                ramp::BLACK,
                SolidOpts::default().no_spec().depth(1),
            );
            fill(&mut p.s, &sh_r(17.0, 25.0 + ff, 7.0, 2.0), hex(0x3c0c10));
            p.s.set(22.0, 25.0 + ff, hex(0xfff2a0));
            for (x, y) in [(11.0, 18.0), (30.0, 20.0)] {
                dots(&mut p.s, hex(0xbfe8ff), &[(x, y + ff * 2.0), (x, y + 1.0 + ff * 2.0)]);
            }
            for (x, tall) in [(30, 12.0), (32, 15.0), (34, 11.0), (36, 13.0)] {
                let bump = if (x / 2) % 2 == f as i32 { 1.0 } else { 0.0 };
                solid(&mut p.s, &sh_r(x as f64, 36.0 - tall - bump, 2.0, tall), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_p(&[(28.0, 30.0), (39.0, 30.0), (37.0, 40.0), (30.0, 40.0)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            true
        }
        "frostbite_franny" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 19.0, 20.0, hex(0xbff0ff), 0.55);
            for (x, y, h, a) in [(7.0, 30.0, 13.0, -0.5), (33.0, 30.0, 13.0, 0.5), (12.0, 12.0, 10.0, -0.9), (28.0, 12.0, 10.0, 0.9)] {
                crystal(&mut p.back, x, y, 6.0, h, a, ramp::ICE);
            }
            solid(&mut p.s, &sh_p(&[(8.0, 40.0), (10.0, 27.0), (14.0, 24.0), (26.0, 24.0), (30.0, 27.0), (32.0, 40.0)]), ramp::ROYAL, SolidOpts::default().depth(3).no_spec());
            solid(&mut p.s, &sh_e(20.0, 15.0 + ff, 13.0, 12.4), ramp::FROST, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_e(20.0, 16.4 + ff, 10.4, 10.0), ramp::WHITE, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_e(20.0, 17.6 + ff, 8.2, 8.4), ramp::ICE, SolidOpts::default().depth(2).no_spec());
            solid(
                &mut p.s,
                &sh_p(&[(12.0, 15.0 + ff), (14.0, 9.0 + ff), (20.0, 8.0 + ff), (26.0, 9.0 + ff), (28.0, 15.0 + ff), (24.0, 12.0 + ff), (22.0, 15.0 + ff), (18.0, 11.0 + ff), (15.0, 14.0 + ff)]),
                ramp::WHITE,
                SolidOpts::default().no_spec().depth(1),
            );
            eyes(&mut p.light, &mut p.s, 20.0, 16.0 + ff, hex(0x2670ff), "fierce", 1);
            bloom(&mut p.light, 20.0, 17.0 + ff, 5.0, hex(0x6ad8ff));
            fill(&mut p.s, &sh_r(17.0, 22.0 + ff, 6.0, 1.0), hex(0x1c3c8c));
            p.s.set(23.0, 21.0 + ff, hex(0x1c3c8c));
            for d in [-1.0, 1.0] {
                dots(&mut p.s, ramp::PINK[2], &[(20.0 + d * 6.0, 20.0 + ff), (20.0 + d * 5.0, 20.0 + ff)]);
            }
            solid(&mut p.s, &sh_l(4.4, &[(11.0, 27.0 + ff), (20.0, 28.6 + ff), (29.0, 27.0 + ff)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(22.0, 28.0 + ff), (27.0, 28.0 + ff), (29.0, 37.0 - ff), (24.0, 38.0 - ff)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            for (x, y) in [(5, 7.0), (35, 12.0), (33, 3.0), (6, 22.0)] {
                sparkle(Some(&mut p.light), &mut p.front, x as f64, y + ((x + f as i32) % 2) as f64, 1, hex(0xe4fbff));
            }
            true
        }
        "wacky_wendell" => {
            solid(&mut p.s, &sh_p(&[(9.0, 27.0), (31.0, 27.0), (35.0, 40.0), (5.0, 40.0)]), ramp::VIOLET, SolidOpts::default().depth(3).no_spec());
            for (x, y) in [(11.0, 34.0), (16.0, 38.0), (28.0, 33.0), (24.0, 37.0)] {
                solid(&mut p.s, &sh_c(x, y, 1.6), ramp::GOLD, SolidOpts::default().no_spec().depth(1));
            }
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 11.0, 17.0 + ff, 5.0, 6.0), ramp::ORANGE, SolidOpts::default().no_spec().depth(2));
            }
            solid(&mut p.s, &sh_e(20.0, 18.0 + ff, 9.6, 10.0), ramp::WHITE, SolidOpts::default().depth(3));
            for d in [-1.0, 1.0] {
                solid(
                    &mut p.s,
                    &sh_p(&[(20.0 + d * 4.0, 12.0 + ff), (20.0 + d * 6.5, 15.0 + ff), (20.0 + d * 4.0, 18.0 + ff), (20.0 + d * 1.5, 15.0 + ff)]),
                    ramp::FROST,
                    SolidOpts::default().no_spec().depth(1),
                );
                fill(&mut p.s, &sh_r(20.0 + d * 4.0 - 1.0, 14.0 + ff, 2.0, 2.0), INK);
                p.s.set(20.0 + d * 4.0 - 1.0, 14.0 + ff, hex(0xffffff));
            }
            solid(&mut p.s, &sh_c(20.0, 19.5 + ff, 2.8), ramp::RED, SolidOpts::default().depth(1));
            bloom(&mut p.light, 20.0, 19.5 + ff, 3.0, hex(0xff4a3a));
            solid(&mut p.s, &sh_p(&[(13.0, 22.0 + ff), (27.0, 22.0 + ff), (24.0, 26.5 + ff), (16.0, 26.5 + ff)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_r(15.0, 23.0 + ff, 10.0, 2.0), hex(0xfff8ee));
            for x in [17.0, 20.0, 22.0] {
                line(&mut p.s, x, 23.0 + ff, x, 24.0 + ff, hex(0x8c8498));
            }
            solid(&mut p.s, &sh_cut(sh_e(20.0, 10.0 + ff, 8.4, 7.0), sh_r(0.0, 10.0 + ff, 40.0, 12.0)), ramp::EMERALD, SolidOpts::default().depth(2).no_spec());
            fill(&mut p.s, &sh_r(19.0, 4.0 + ff, 2.0, 4.0), ramp::GOLD[2]);
            let px = if f != 0 { 5.0 } else { 2.0 };
            let pr = if f != 0 { 4.4 } else { 2.0 };
            solid(&mut p.s, &sh_e(20.0 - px, 3.0 + ff, pr, 1.4), ramp::RED, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_e(20.0 + px, 3.0 + ff, pr, 1.4), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_p(&[(20.0, 29.0 + ff), (20.0 + d * 8.0, 26.0 + ff), (20.0 + d * 8.0, 32.0 + ff)]), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            }
            solid(&mut p.s, &sh_c(20.0, 29.0 + ff, 2.0), ramp::RED, SolidOpts::default().no_spec().depth(1));
            coin(&mut p.front, 4.0, 25.0 - ff * 3.0, 2.6);
            coin(&mut p.front, 36.0, 20.0 + ff * 3.0, 2.6);
            true
        }
        "mr_margin" => {
            for (x, top) in [(1, 12), (8, 20), (29, 17), (35, 8)] {
                fill(&mut p.back, &sh_r(x as f64, top as f64, 5.0, (40 - top) as f64), hex(0x2c3c64));
                let mut y = top + 2;
                while y < 38 {
                    let c = if (y + x + f as i32) % 3 != 0 { hex(0xffe48a) } else { hex(0x8cb4e4) };
                    dots(&mut p.back, c, &[((x + 1) as f64, y as f64), ((x + 3) as f64, y as f64)]);
                    y += 4;
                }
            }
            solid(&mut p.s, &sh_p(&[(8.0, 27.0), (15.0, 24.0), (25.0, 24.0), (32.0, 27.0), (36.0, 40.0), (4.0, 40.0)]), ramp::BLACK, SolidOpts::default().depth(3).no_spec());
            solid(&mut p.s, &sh_p(&[(15.0, 24.0), (25.0, 24.0), (20.0, 33.0)]), ramp::WHITE, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(19.0, 26.0), (21.0, 26.0), (22.0, 34.0), (20.0, 37.0), (18.0, 34.0)]), ramp::EMERALD, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_p(&[(12.0, 9.0 + ff), (28.0, 9.0 + ff), (28.0, 20.0 + ff), (24.0, 25.0 + ff), (16.0, 25.0 + ff), (12.0, 20.0 + ff)]), ramp::SKIN, SolidOpts::default().depth(3).no_spec());
            solid(
                &mut p.s,
                &sh_p(&[(11.0, 14.0 + ff), (11.0, 7.0 + ff), (16.0, 3.0 + ff), (28.0, 4.0 + ff), (29.0, 13.0 + ff), (27.0, 9.0 + ff), (15.0, 9.0 + ff), (13.0, 11.0 + ff)]),
                ramp::STEEL,
                SolidOpts::default().depth(2).no_spec(),
            );
            for x in [14.0, 21.0] {
                solid(&mut p.s, &sh_r(x, 13.0 + ff, 6.0, 5.0), ramp::BLACK, SolidOpts::default().no_spec().depth(1));
                fill(&mut p.s, &sh_r(x + 1.0, 14.0 + ff, 4.0, 3.0), if f != 0 { hex(0x9cff8c) } else { hex(0xc8f0ff) });
                p.s.set(x + 1.0, 14.0 + ff, hex(0xffffff));
                bloom(&mut p.light, x + 3.0, 15.0 + ff, 3.0, hex(0x6cff8a));
            }
            line(&mut p.s, 19.0, 14.0 + ff, 21.0, 14.0 + ff, INK);
            for d in [-1.0, 1.0] {
                line(&mut p.s, 20.0 + d * 7.0, 11.0 + ff, 20.0 + d * 2.0, 12.0 + ff, ramp::STEEL[1]);
            }
            line(&mut p.s, 19.0, 19.0 + ff, 20.0, 20.0 + ff, ramp::SKIN[1]);
            path(&mut p.s, hex(0x5c1a14), &[(16.0, 22.0 + ff), (22.0, 22.0 + ff), (24.0, 21.0 + ff)]);
            solid(&mut p.s, &sh_r(26.0, 31.0 - ff, 12.0, 9.0), ramp::LEATHER, SolidOpts::default().depth(2).no_spec());
            path(&mut p.s, ramp::GOLD[2], &[(29.0, 31.0 - ff), (29.0, 29.0 - ff), (34.0, 29.0 - ff), (34.0, 31.0 - ff)]);
            fill(&mut p.s, &sh_r(31.0, 34.0 - ff, 2.0, 2.0), ramp::GOLD[3]);
            for i in 0..3 {
                coin(&mut p.s, 7.0, 38.0 - i as f64 * 3.0, 3.0);
            }
            coin(&mut p.front, 6.0 + ff, 20.0 - ff * 3.0, 2.4);
            true
        }
        "nonna_nera" => {
            for i in 0..5 {
                let fi = i as f64;
                flame(Some(&mut p.light), &mut p.back, 6.0 + fi * 7.0, 30.0, 8.0, 22.0 - (fi - 2.0).abs() * 3.0, (f + i as u8) % 2, 0.0);
            }
            each(&mut p.back, &sh_r(0.0, 0.0, 40.0, 40.0), |l, x, y| {
                if l.get(x, y) != TRANSPARENT {
                    l.blend(x as f64, y as f64, hex(0x5a14a0), 0.78);
                }
            });
            solid(&mut p.s, &sh_p(&[(6.0, 40.0), (9.0, 25.0), (14.0, 21.0), (26.0, 21.0), (31.0, 25.0), (34.0, 40.0)]), ramp::VAMP, SolidOpts::default().depth(3).no_spec());
            let mut x = 8;
            while x <= 32 {
                line(&mut p.s, x as f64, 37.0, (x + 1) as f64, 39.0, ramp::VIOLET[3]);
                x += 4;
            }
            solid(&mut p.s, &sh_e(20.0, 8.0 + ff, 6.4, 5.0), ramp::ASH, SolidOpts::default().depth(2).no_spec());
            line(&mut p.s, 13.0, 4.0 + ff, 27.0, 11.0 + ff, ramp::WOOD[3]);
            dots(&mut p.s, ramp::MAGIC[3], &[(13.0, 4.0 + ff), (27.0, 11.0 + ff)]);
            solid(&mut p.s, &sh_e(20.0, 18.0 + ff, 9.0, 9.4), ramp::SKIN, SolidOpts::default().depth(3));
            solid(
                &mut p.s,
                &sh_p(&[(11.0, 18.0 + ff), (11.0, 12.0 + ff), (15.0, 9.0 + ff), (20.0, 11.0 + ff), (25.0, 9.0 + ff), (29.0, 12.0 + ff), (29.0, 18.0 + ff), (26.0, 13.0 + ff), (20.0, 14.0 + ff), (14.0, 13.0 + ff)]),
                ramp::ASH,
                SolidOpts::default().no_spec().depth(1),
            );
            eyes(&mut p.light, &mut p.s, 20.0, 16.0 + ff, hex(0xe45cff), "glow", 1);
            for d in [-1.0, 1.0] {
                each(&mut p.s, &sh_cut(sh_e(20.0 + d * 4.0, 17.5 + ff, 3.8, 3.0), sh_e(20.0 + d * 4.0, 17.5 + ff, 2.8, 2.1)), |l, x, y| {
                    l.set_i(x, y, ramp::GOLD[2]);
                });
                line(&mut p.s, 20.0 + d * 6.0, 22.0 + ff, 20.0 + d * 5.0, 24.0 + ff, ramp::SKIN[1]);
            }
            solid(&mut p.s, &sh_p(&[(19.0, 18.0 + ff), (21.0, 18.0 + ff), (23.0, 23.0 + ff), (19.0, 23.0 + ff)]), ramp::SKIN, SolidOpts::default().no_spec().depth(1));
            path(&mut p.s, hex(0x4c0a20), &[(17.0, 25.0 + ff), (19.0, 26.0 + ff), (23.0, 25.0 + ff)]);
            solid(&mut p.s, &sh_p(&[(9.0, 25.0), (20.0, 31.0), (31.0, 25.0), (28.0, 23.0), (20.0, 28.0), (12.0, 23.0)]), ramp::VIOLET, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_c(20.0, 31.0, 2.4), ramp::MAGIC, SolidOpts::default().no_spec());
            bloom(&mut p.light, 20.0, 31.0, 5.0, hex(0xd45cff));
            solid(&mut p.s, &sh_l(2.8, &[(31.0, 39.0), (36.0, 20.0 - ff)]), ramp::WOOD, SolidOpts::default().no_spec().depth(1));
            glow(Some(&mut p.light), &mut p.front, 36.0, 15.0 - ff, 6.0, hex(0xc45cff), 0.8);
            solid(&mut p.s, &sh_c(36.0, 16.0 - ff, 3.0), ramp::MAGIC, SolidOpts::default().depth(1));
            for (x, y) in [(4, 8.0), (32, 5.0), (7, 18.0)] {
                sparkle(Some(&mut p.light), &mut p.front, x as f64, y - (((x + f as i32) % 2) * 2) as f64, 1, hex(0xf0b4ff));
            }
            true
        }
        "kitten_slice" => {
            chef(p, f, 22.0, "cute");
            true
        }
        _ => false,
    }
}
