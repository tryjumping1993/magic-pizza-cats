//! Core 46 card illustrations, card back (40x56), and booster packs (33x45)
//! ported from `kds_cards_pixel.js`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::pix::*;

pub const CORE_ART_KEYS: &[&str] = &[
    // Marinara (8)
    "pep_prowler",
    "sriracha_tabby",
    "calzone_bomber",
    "oven_spark_kit",
    "woodfired_drake",
    "blaze_spell",
    "hot_honey_spell",
    "flash_bake",
    // Mozzarella (8)
    "crust_sentinel",
    "mozz_cleric",
    "parm_paladin",
    "dough_squire",
    "kitten_barracks",
    "skillet_shield",
    "basil_blessing",
    "grand_feast",
    // Basil (7)
    "herb_gardener",
    "pesto_panther",
    "olive_stalker",
    "sourdough_golem",
    "giant_doughball",
    "extra_proofing",
    "fresh_oregano",
    // Truffle (7)
    "alley_cat",
    "vamp_whiskers",
    "truffle_assassin",
    "ash_necro",
    "charred_hex",
    "oven_ash_nova",
    "midnight_snack",
    // Oven Frost (7)
    "dough_acrobat",
    "freezer_lynx",
    "sphinx_chef",
    "recipe_scroll",
    "peel_bounce",
    "deep_chill",
    "twin_slice",
    // Cast Iron (4)
    "delivery_kitten",
    "garlic_wall",
    "cast_iron_pan",
    "golden_cutter",
    // Curses & Tokens (5)
    "burnt_crust",
    "moldy_dough",
    "grease_fire",
    "unpaid_invoice",
    "kitten_slice",
];

pub fn scene_for(id: &str) -> Option<&'static str> {
    match id {
        "pep_prowler" | "sriracha_tabby" | "calzone_bomber" | "oven_spark_kit"
        | "woodfired_drake" | "blaze_spell" | "hot_honey_spell" | "flash_bake" => Some("marinara"),
        "crust_sentinel" | "mozz_cleric" | "parm_paladin" | "dough_squire"
        | "kitten_barracks" | "skillet_shield" | "basil_blessing" | "grand_feast"
        | "kitten_slice" => Some("mozzarella"),
        "herb_gardener" | "pesto_panther" | "olive_stalker" | "sourdough_golem"
        | "giant_doughball" | "extra_proofing" | "fresh_oregano" => Some("basil"),
        "alley_cat" | "vamp_whiskers" | "truffle_assassin" | "ash_necro"
        | "charred_hex" | "oven_ash_nova" | "midnight_snack" => Some("truffle"),
        "dough_acrobat" | "freezer_lynx" | "sphinx_chef" | "recipe_scroll"
        | "peel_bounce" | "deep_chill" | "twin_slice" => Some("oven"),
        "delivery_kitten" | "garlic_wall" | "cast_iron_pan" | "golden_cutter" => Some("iron"),
        "burnt_crust" | "moldy_dough" | "grease_fire" | "unpaid_invoice" => Some("shadow"),
        _ => None,
    }
}

pub fn draw(id: &str, p: &mut PixelCtx, f: u8, rand: &mut Seeded) -> bool {
    let ff = f as f64;
    match id {
        // --- Marinara ---
        "pep_prowler" => {
            streaks(&mut p.back, hex(0xffd45a), &[(13.0, 1.0 - ff, 8.0), (19.0, 0.0, 6.0 + ff), (25.0, 2.0 - ff, 9.0)]);
            cat(
                p,
                f,
                CatOpts {
                    coat: "orange",
                    x: 23.0,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    ..Default::default()
                },
            );
            pizza(&mut p.s, 11.0, 31.0 + ff, 7.0, 1.0);
            true
        }
        "sriracha_tabby" => {
            solid(
                &mut p.back,
                &sh_l(3.4, &[(2.0, 33.0), (14.0, 22.0), (28.0, 11.0), (39.0, 7.0)]),
                ramp::FIRE,
                SolidOpts::default().no_edge().no_spec().depth(1),
            );
            cat(
                p,
                f,
                CatOpts {
                    coat: "crimson",
                    x: 22.0,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| headband(s, hx, hy, ramp::GOLD, hex(0xe0241c)))),
                    ..Default::default()
                },
            );
            sword(&mut p.s, 9.0, 31.0 + ff, 4.0, 6.0 + ff, ramp::STEEL, ramp::GOLD, 3.2);
            solid(&mut p.s, &sh_e(10.0, 32.0 + ff, 3.0, 2.6), ramp::CRIMSON, SolidOpts::default().no_spec().depth(1));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 8.0 + ff * 2.0, 2, hex(0xfff6cc));
            true
        }
        "calzone_bomber" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "orange",
                    x: 17.0,
                    hat: Some(Box::new(|s, _, hx, hy| goggles(s, hx, hy, ramp::GOLD, ramp::ICE))),
                    ..Default::default()
                },
            );
            solid(
                &mut p.s,
                &sh_cut(sh_e(29.0, 36.0, 9.6, 9.6), sh_r(18.0, 36.0, 24.0, 10.0)),
                ramp::CRUST,
                SolidOpts::default().depth(2),
            );
            for i in 0..8 {
                solid(&mut p.s, &sh_c(21.0 + i as f64 * 2.3, 36.4, 1.4), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
            }
            path(&mut p.s, INK, &[(30.0, 27.0), (31.0, 24.0), (34.0, 22.0)]);
            sparkle(Some(&mut p.light), &mut p.front, 34.0, 21.0 - ff, 2 + f as i32, hex(0xffd84a));
            let mut fuse_rand = Seeded::new("fuse");
            motes(&mut p.light, &mut p.front, &mut fuse_rand, 5, &[hex(0xfff0a0), hex(0xff8a2a)], [29.0, 15.0, 38.0, 25.0], f);
            true
        }
        "oven_spark_kit" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 22.0, 19.0, hex(0xff8a14), 0.7);
            flame(Some(&mut p.light), &mut p.back, 11.0, 41.0, 22.0, 36.0, f, -4.0);
            flame(Some(&mut p.light), &mut p.back, 30.0, 41.0, 22.0, 38.0, 1 - f, 4.0);
            flame(Some(&mut p.light), &mut p.back, 4.0, 30.0, 9.0, 19.0, 1 - f, -1.0);
            flame(Some(&mut p.light), &mut p.back, 37.0, 29.0, 9.0, 20.0, f, 1.0);
            for px in &mut p.back.px {
                if *px != TRANSPARENT {
                    *px = mix(*px, hex(0x4c0610), 0.3);
                }
            }
            cat(
                p,
                f,
                CatOpts {
                    coat: "orange",
                    y: 3.0,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", ..Default::default() },
                    ..Default::default()
                },
            );
            glow(Some(&mut p.light), &mut p.back, 20.0, 35.0, 9.0, hex(0xffd23c), 0.8);
            flame(Some(&mut p.light), &mut p.s, 20.0, 40.0, 11.0, 12.0, 1 - f, 0.0);
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 6.4, 37.0 - ff, 3.2, 2.6), ramp::ORANGE, SolidOpts::default().no_spec().depth(1));
            }
            sparkle(Some(&mut p.light), &mut p.front, 5.0 + ff, 9.0, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 35.0 - ff, 6.0, 1, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 36.0 - ff, 1, hex(0xfff6cc));
            true
        }
        "woodfired_drake" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "crimson",
                    x: 17.0,
                    tail: false,
                    head: CatHeadOpts { mood: "roar", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| horns(s, hx, hy))),
                    behind: Some(Box::new(move |s, _, _, _| bat_wings(s, 18.0, 23.0, ramp::RED, 19.0, ff))),
                    ..Default::default()
                },
            );
            let mut tongue = |color: Color, pts: &[(f64, f64)]| {
                let shifted: Vec<(f64, f64)> = pts
                    .iter()
                    .enumerate()
                    .map(|(i, &(x, y))| (x, y + if i % 2 != 0 { ff } else { 0.0 }))
                    .collect();
                fill(&mut p.front, &sh_p(&shifted), color);
            };
            tongue(
                ramp::FIRE[1],
                &[
                    (18.0, 26.0), (24.0, 23.0), (27.0, 26.0), (33.0, 21.0), (32.0, 27.0), (40.0, 25.0),
                    (36.0, 30.0), (40.0, 35.0), (33.0, 33.0), (35.0, 39.0), (27.0, 33.0), (23.0, 35.0), (21.0, 29.0),
                ],
            );
            tongue(
                ramp::FIRE[2],
                &[
                    (19.0, 26.0), (25.0, 25.0), (28.0, 28.0), (32.0, 25.0), (32.0, 29.0), (38.0, 28.0),
                    (34.0, 31.0), (37.0, 34.0), (31.0, 32.0), (31.0, 36.0), (26.0, 31.0), (23.0, 32.0),
                ],
            );
            tongue(
                ramp::FIRE[3],
                &[(20.0, 26.0), (26.0, 27.0), (32.0, 28.0), (30.0, 30.0), (34.0, 32.0), (28.0, 31.0), (23.0, 30.0)],
            );
            line(&mut p.front, 20.0, 27.0, 27.0, 29.0, ramp::FIRE[4]);
            line(&mut p.front, 21.0, 28.0, 24.0, 29.0, hex(0xffffff));
            bloom(&mut p.light, 28.0, 29.0, 7.0, hex(0xff7a14));
            let mut br_rand = Seeded::new("breath");
            motes(&mut p.light, &mut p.front, &mut br_rand, 6, &[hex(0xfff0a0), hex(0xff8a2a)], [27.0, 16.0, 39.0, 38.0], f);
            true
        }
        "blaze_spell" => {
            fill(
                &mut p.back,
                &sh_p(&[(1.0, 2.0 + ff), (15.0, 5.0), (20.0, 12.0), (32.0, 17.0), (19.0, 33.0), (11.0, 24.0), (9.0, 15.0), (3.0, 13.0)]),
                ramp::FIRE[1],
            );
            fill(&mut p.back, &sh_p(&[(5.0, 6.0 + ff), (17.0, 12.0), (30.0, 19.0), (20.0, 30.0), (13.0, 20.0)]), ramp::FIRE[2]);
            fill(&mut p.back, &sh_p(&[(11.0, 11.0 + ff), (28.0, 20.0), (20.0, 27.0)]), ramp::FIRE[3]);
            path(&mut p.back, ramp::FIRE[4], &[(9.0, 9.0 + ff), (18.0, 17.0), (24.0, 21.0)]);
            solid(&mut p.s, &sh_c(24.0, 25.0, 10.0), ramp::FIRE, SolidOpts::default().depth(3));
            solid(
                &mut p.s,
                &sh_c(22.0, 23.0, 4.6),
                [hex(0xe0540e), hex(0xffb222), hex(0xffe46a), hex(0xfffbd0), hex(0xffffff)],
                SolidOpts::default().no_edge(),
            );
            let crater = [hex(0x2c0806), hex(0x4c100a), hex(0x7c1c0c), hex(0xb43c14), hex(0xff8a2a)];
            for (x, y, r) in [(28.0, 28.0, 2.2), (20.0, 31.0, 1.6), (30.0, 21.0, 1.4)] {
                solid(&mut p.s, &sh_c(x, y, r), crater, SolidOpts::default().no_spec().depth(1));
            }
            bloom(&mut p.light, 24.0, 25.0, 9.0, hex(0xff8a14));
            motes(&mut p.light, &mut p.front, rand, 14, &[hex(0xffe27a), hex(0xff7a20)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }
        "hot_honey_spell" => {
            flame(Some(&mut p.light), &mut p.back, 18.0, 24.0, 22.0, 24.0, f, -2.0);
            for px in &mut p.back.px {
                if *px != TRANSPARENT {
                    *px = mix(*px, hex(0x3c040c), 0.2);
                }
            }
            let jar_sh = sh_u(vec![sh_r(8.0, 17.0, 21.0, 21.0), sh_r(10.0, 15.0, 17.0, 25.0)]);
            solid(&mut p.s, &jar_sh, ramp::CHEESE, SolidOpts::default().depth(4).no_spec());
            gradient(
                &mut p.s,
                &sh_r(10.0, 19.0, 17.0, 18.0),
                &[hex(0xffd23c), hex(0xf4a418), hex(0xd0700c), hex(0xa84a06)],
                |x, y| (y - 19.0) / 19.0 + (x - 10.0) / 60.0,
            );
            line(&mut p.s, 11.0, 20.0, 11.0, 33.0, hex(0xfff6ac));
            line(&mut p.s, 12.0, 20.0, 12.0, 24.0, hex(0xffffff));
            solid(&mut p.s, &sh_r(12.0, 25.0, 13.0, 9.0), ramp::CREAM, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(2.8, &[(15.0, 27.0), (19.0, 30.0), (22.0, 31.0)]), ramp::RED, SolidOpts::default().depth(1).no_spec());
            dots(&mut p.s, ramp::LEAF[2], &[(14.0, 26.0), (13.0, 26.0), (14.0, 25.0)]);
            let cloth = sh_p(&[
                (7.0, 10.0), (11.0, 7.0), (26.0, 7.0), (30.0, 10.0), (31.0, 17.0),
                (27.0, 15.0), (23.0, 17.0), (18.0, 15.0), (14.0, 17.0), (10.0, 15.0), (6.0, 17.0),
            ]);
            solid(&mut p.s, &cloth, ramp::RED, SolidOpts::default().depth(1).no_spec());
            each(&mut p.s, &cloth, |l, x, y| {
                if (x >> 1) % 2 == 0 && (y >> 1) % 2 == 0 {
                    l.set_i(x, y, ramp::WHITE[2]);
                }
            });
            line(&mut p.s, 9.0, 13.0, 28.0, 13.0, ramp::DOUGH[2]);
            solid(&mut p.s, &sh_l(2.6, &[(31.0, 20.0), (38.0, 4.0)]), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_e(31.0, 23.0, 4.2, 4.8), ramp::CRUST, SolidOpts::default().depth(1));
            for y in [21.0, 23.0, 25.0] {
                line(&mut p.s, 28.0, y, 33.0, y, ramp::CRUST[0]);
            }
            line(&mut p.s, 31.0, 28.0, 31.0, 33.0 + ff, ramp::CHEESE[3]);
            solid(&mut p.s, &sh_e(31.0, 35.0 + ff, 1.8, 2.2), ramp::CHEESE, SolidOpts::default().depth(1).no_spec());
            solid(&mut p.s, &sh_l(3.8, &[(3.0, 28.0), (4.0, 34.0), (8.0, 38.0), (13.0, 39.0)]), ramp::RED, SolidOpts::default().depth(1));
            dots(&mut p.s, ramp::LEAF[2], &[(2.0, 25.0), (2.0, 26.0), (3.0, 26.0), (3.0, 25.0), (1.0, 24.0)]);
            sparkle(Some(&mut p.light), &mut p.front, 24.0, 20.0, 2 - f as i32, hex(0xffffff));
            bloom(&mut p.light, 18.0, 24.0, 8.0, hex(0xa85a08));
            motes(&mut p.light, &mut p.front, rand, 8, &[hex(0xffe27a), hex(0xff8a2a)], [2.0, 2.0, 38.0, 18.0], f);
            true
        }
        "flash_bake" => {
            rays(&mut p.bg, 20.0, 21.0, 14.0, hex(0xffd45a), 0.55, ff * 0.18);
            glow(Some(&mut p.light), &mut p.back, 20.0, 21.0, 20.0, hex(0xff7a14), 0.85);
            for i in 0..12 {
                let a = (i as f64) / 12.0 * TAU + if f != 0 { 0.26 } else { 0.0 };
                let long = if i % 2 != 0 { 19.0 } else { 15.0 };
                let pts = turn(20.0, 21.0, a, &[(-3.6, -9.0), (-1.0, -13.0), (1.6, -long), (3.6, -9.0)]);
                fill(&mut p.back, &sh_p(&pts), if i % 2 != 0 { ramp::FIRE[2] } else { ramp::FIRE[3] });
            }
            solid(&mut p.s, &sh_c(20.0, 21.0, 12.4 + ff * 0.5), ramp::FIRE, SolidOpts::default().depth(2).no_spec());
            pizza(&mut p.s, 20.0, 21.0, 10.4, 1.0);
            each(&mut p.s, &sh_cut(sh_c(20.0, 21.0, 10.4), sh_c(21.6, 22.6, 10.4)), |l, x, y| {
                l.set_i(x, y, hex(0xfffbd0));
            });
            steam(&mut p.front, 17.0, 9.0, f);
            sparkle(Some(&mut p.light), &mut p.front, 11.0, 12.0, 3 - f as i32, hex(0xffffff));
            bloom(&mut p.light, 20.0, 21.0, 11.0, hex(0xe0841a));
            motes(&mut p.light, &mut p.front, rand, 16, &[hex(0xfff2a8), hex(0xff8a2a)], [2.0, 2.0, 38.0, 38.0], f);
            true
        }

        // --- Mozzarella ---
        "crust_sentinel" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "cream",
                    x: 24.0,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| helm(s, hx, hy, ramp::STEEL, None))),
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_p(&[(3.0, 20.0), (10.0, 18.0), (18.0, 20.0), (17.0, 31.0), (10.0, 39.0), (4.0, 31.0)]), ramp::CRUST, SolidOpts::default().depth(2));
            solid(&mut p.s, &sh_p(&[(5.0, 22.0), (10.0, 21.0), (16.0, 22.0), (15.0, 30.0), (10.0, 36.0), (6.0, 30.0)]), ramp::CHEESE, SolidOpts::default().no_spec().depth(1));
            fill(&mut p.s, &sh_u(vec![sh_r(9.0, 22.0, 3.0, 13.0), sh_r(6.0, 25.0, 9.0, 3.0)]), ramp::SAUCE[2]);
            solid(&mut p.s, &sh_c(10.5, 26.5, 2.4), ramp::GOLD, SolidOpts::default().no_spec());
            for (x, y) in [(4.0, 20.0), (8.0, 19.0), (13.0, 19.0), (17.0, 21.0), (17.0, 27.0), (14.0, 34.0), (7.0, 34.0), (4.0, 27.0)] {
                p.s.set(x, y, ramp::CRUST[4]);
            }
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 17.0 + ff, 2, hex(0xfff6cc));
            true
        }
        "mozz_cleric" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "cream",
                    x: 17.0,
                    head: CatHeadOpts { mood: "cute", ..Default::default() },
                    body: Some(Box::new(|s, _, _, _| {
                        solid(s, &sh_p(&[(11.0, 26.0), (23.0, 26.0), (27.0, 40.0), (7.0, 40.0)]), ramp::WHITE, SolidOpts::default().depth(2).no_spec());
                        fill(s, &sh_r(16.0, 26.0, 2.0, 14.0), ramp::GOLD[2]);
                        line(s, 8.0, 38.0, 26.0, 38.0, ramp::GOLD[2]);
                        dots(s, hex(0x4ad0ff), &[(16.0, 29.0), (17.0, 29.0)]);
                    })),
                    ..Default::default()
                },
            );
            halo(&mut p.light, &mut p.s, 17.0, 4.0 + ff);
            line(&mut p.s, 33.0, 14.0, 33.0, 39.0, ramp::WOOD[2]);
            line(&mut p.s, 34.0, 14.0, 34.0, 39.0, ramp::WOOD[1]);
            glow(Some(&mut p.light), &mut p.back, 33.5, 11.0, 9.0, hex(0xfff0a0), 0.9);
            solid(&mut p.s, &sh_c(33.5, 11.0, 4.0), ramp::CHEESE, SolidOpts::default().depth(1));
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 10.0, 3 - f as i32, hex(0xffffff));
            heart(&mut p.front, 4.0, 10.0 - ff);
            heart(&mut p.front, 28.0, 28.0 + ff);
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xfff6c0)], [4.0, 4.0, 36.0, 36.0], f);
            true
        }
        "parm_paladin" => {
            sword(&mut p.s, 8.0, 28.0 + ff, 5.0, 3.0 + ff, ramp::STEEL, ramp::GOLD, 4.4);
            cat(
                p,
                f,
                CatOpts {
                    coat: "gold",
                    x: 23.0,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    hat: Some(Box::new(|s, _, hx, hy| helm(s, hx, hy, ramp::STEEL, Some(ramp::RED)))),
                    body: Some(Box::new(|s, _, _, _| {
                        solid(s, &sh_p(&[(16.0, 26.0), (30.0, 26.0), (29.0, 35.0), (23.0, 39.0), (17.0, 35.0)]), ramp::STEEL, SolidOpts::default().depth(2));
                        fill(s, &sh_u(vec![sh_r(22.0, 27.0, 2.0, 11.0), sh_r(18.0, 30.0, 10.0, 1.0)]), ramp::GOLD[2]);
                        solid(s, &sh_c(23.0, 30.5, 2.0), ramp::RED, SolidOpts::default().no_spec());
                        for x in [14.5, 31.5] {
                            solid(s, &sh_e(x, 28.0, 4.0, 3.2), ramp::GOLD, SolidOpts::default().no_spec());
                        }
                    })),
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_e(9.0, 30.0 + ff, 3.0, 2.6), ramp::GOLD, SolidOpts::default().no_spec().depth(1));
            sparkle(Some(&mut p.light), &mut p.front, 6.0, 9.0, 2 - f as i32, hex(0xfff6cc));
            true
        }
        "dough_squire" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "cream",
                    y: -2.0,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", ..Default::default() },
                    body: Some(Box::new(|s, _, x, _| apron(s, x, ramp::FROST))),
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_e(20.0, 36.0, 13.0, 6.4 - ff * 0.4), ramp::DOUGH, SolidOpts::default().depth(2));
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 6.4, 31.6 + ff, 3.4, 2.6), ramp::CREAM, SolidOpts::default().no_spec().depth(1));
            }
            path(&mut p.s, ramp::DOUGH[4], &[(13.0, 35.0), (17.0, 33.0), (22.0, 33.0)]);
            for i in 0..18 {
                let x = 6.0 + rand.next_f64() * 28.0;
                let y = 28.0 + rand.next_f64() * 11.0;
                p.front.set(x, y, if i % 2 != 0 { hex(0xfffaf0) } else { hex(0xf4e4c8) });
            }
            true
        }
        "kitten_barracks" => {
            let tower = sh_u(vec![
                sh_r(8.0, 12.0, 24.0, 24.0),
                sh_r(8.0, 8.0, 4.0, 5.0),
                sh_r(15.0, 8.0, 4.0, 5.0),
                sh_r(22.0, 8.0, 4.0, 5.0),
                sh_r(28.0, 8.0, 4.0, 5.0),
            ]);
            solid(&mut p.s, &tower, ramp::STONE, SolidOpts::default().depth(2).no_spec());
            for y in [18.0, 25.0, 31.0] {
                line(&mut p.s, 9.0, y, 30.0, y, ramp::STONE[1]);
            }
            for (x, y) in [(14.0, 13.0), (26.0, 13.0), (11.0, 19.0), (29.0, 19.0), (14.0, 26.0), (26.0, 26.0)] {
                line(&mut p.s, x, y, x, y + 5.0, ramp::STONE[1]);
            }
            solid(&mut p.s, &arch(15.0, 20.0, 10.0, 16.0), ramp::WOOD, SolidOpts::default().depth(1).no_spec());
            line(&mut p.s, 20.0, 24.0, 20.0, 35.0, ramp::WOOD[0]);
            line(&mut p.s, 20.0, 8.0, 20.0, 1.0, ramp::WOOD[1]);
            solid(&mut p.s, &sh_p(&[(21.0, 1.0), (29.0, 2.0 + ff), (27.0, 4.0), (29.0, 6.0 - ff), (21.0, 6.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            kitten(&mut p.s, 8.0, 29.0, "orange", f);
            kitten(&mut p.s, 32.0, 29.0, "cream", 1 - f);
            sword(&mut p.s, 4.0, 36.0, 2.0, 24.0, ramp::STEEL, ramp::GOLD, 2.0);
            sword(&mut p.s, 36.0, 36.0, 38.0, 24.0, ramp::STEEL, ramp::GOLD, 2.0);
            true
        }
        "skillet_shield" => {
            glow(Some(&mut p.light), &mut p.back, 18.0, 22.0, 19.0, hex(0xffd86a), 0.55);
            skillet(&mut p.s, 18.0, 23.0, 13.0, 0.72, 1.0);
            each(&mut p.s, &sh_cut(sh_c(18.0, 23.0, 9.4), sh_c(18.0, 23.0, 8.2)), |l, x, y| {
                l.set_i(x, y, if y + x < 41 { ramp::GOLD[3] } else { ramp::GOLD[1] });
            });
            solid(&mut p.s, &sh_u(vec![sh_e(18.0, 26.0, 4.0, 3.2), sh_c(18.0, 24.4, 2.4)]), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            for (x, y) in [(13.4, 21.6), (16.0, 18.4), (20.0, 18.4), (22.6, 21.6)] {
                solid(&mut p.s, &sh_e(x, y, 1.6, 1.9), ramp::GOLD, SolidOpts::default().depth(1).no_spec());
            }
            for (x, y, r) in [(8.0, 11.0, 4), (15.0, 6.0, 2), (5.0, 20.0, 2)] {
                sparkle(Some(&mut p.light), &mut p.front, x, y, r - f as i32, hex(0xffd84a));
            }
            streaks(&mut p.front, hex(0xfff2a8), &[(3.0, 1.0, 4.0 + ff), (14.0, 0.0, 3.0)]);
            path(&mut p.front, hex(0xfff2a8), &[(12.0, 1.0), (13.0, 4.0 + ff)]);
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xfff0a0), hex(0xff9a2a)], [3.0, 4.0, 20.0, 24.0], f);
            true
        }
        "basil_blessing" => {
            rays(&mut p.bg, 20.0, 18.0, 12.0, hex(0xfff0a0), 0.4, ff * 0.2);
            glow(Some(&mut p.light), &mut p.back, 20.0, 22.0, 18.0, hex(0xffd84a), 0.6);
            solid(
                &mut p.s,
                &sh_p(&[
                    (15.0, 12.0), (25.0, 12.0), (30.0, 18.0), (33.0, 30.0), (37.0, 38.0),
                    (31.0, 36.0), (27.0, 39.0), (23.0, 36.0), (20.0, 39.0), (17.0, 36.0),
                    (13.0, 39.0), (9.0, 36.0), (3.0, 38.0), (7.0, 30.0), (10.0, 18.0),
                ]),
                ramp::GOLD,
                SolidOpts::default().depth(3),
            );
            for (a, b) in [((16.0, 17.0), (11.0, 35.0)), ((24.0, 17.0), (29.0, 35.0)), ((20.0, 20.0), (20.0, 36.0))] {
                path(&mut p.s, ramp::GOLD[4], &[a, b]);
            }
            solid(&mut p.s, &sh_p(&[(14.0, 12.0), (20.0, 15.0), (26.0, 12.0), (24.0, 17.0), (20.0, 19.0), (16.0, 17.0)]), ramp::CREAM, SolidOpts::default().no_spec().depth(1));
            for (len, a) in [(8.0, -2.9), (8.0, -0.24), (6.0, 2.4), (6.0, 0.74)] {
                leaf(&mut p.s, 20.0, 19.0, len, a, ramp::LEAF);
            }
            solid(&mut p.s, &sh_c(20.0, 18.6, 2.6), ramp::LEAF, SolidOpts::default());
            halo(&mut p.light, &mut p.s, 20.0, 6.0 - ff);
            sparkle(Some(&mut p.light), &mut p.front, 7.0, 12.0 + ff, 2, hex(0xfff6cc));
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 17.0 - ff, 2, hex(0xfff6cc));
            motes(&mut p.light, &mut p.front, rand, 10, &[hex(0xffffff), hex(0xfff0a0)], [5.0, 5.0, 35.0, 35.0], f);
            true
        }
        "grand_feast" => {
            skillet(&mut p.s, 18.0, 28.0, 15.0, 0.12, 0.58);
            pizza(&mut p.s, 18.0, 27.0, 12.4, 0.54);
            slice(&mut p.s, 29.0, 13.0 - ff, 9.0, 0.75);
            for x in [3.0, 35.0] {
                solid(&mut p.s, &sh_r(x, 27.0, 3.0, 11.0), ramp::CREAM, SolidOpts::default().no_spec().depth(1));
                flame(Some(&mut p.light), &mut p.s, x + 1.5, 27.0, 3.0, 6.0, f, 0.0);
            }
            steam(&mut p.front, 15.0, 19.0, f);
            true
        }

        // --- Basil ---
        "herb_gardener" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "druid",
                    x: 17.0,
                    hat: Some(Box::new(|s, _, hx, hy| straw_hat(s, hx, hy))),
                    body: Some(Box::new(|s, _, _, _| {
                        for i in 0..5 {
                            let fi = i as f64;
                            leaf(s, 17.0 + (fi - 2.0) * 2.4, 25.0, 8.0, 1.57 + (fi - 2.0) * 0.34, ramp::LEAF);
                        }
                    })),
                    ..Default::default()
                },
            );
            line(&mut p.s, 32.0, 40.0, 33.0, 22.0, ramp::WOOD[2]);
            leaf(&mut p.s, 33.0, 23.0, 8.0, -2.6, ramp::LEAF);
            leaf(&mut p.s, 33.0, 23.0, 8.0, -0.6, ramp::LEAF);
            leaf(&mut p.s, 33.0, 22.0, 7.0, -1.6, ramp::LEAF);
            glow(Some(&mut p.light), &mut p.back, 33.0, 19.0, 9.0, hex(0xa8ff6a), 0.8);
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 12.0 - ff, 1 + f as i32, hex(0xcaff7a));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xd4ff8a)], [24.0, 6.0, 38.0, 24.0], f);
            true
        }
        "pesto_panther" => {
            for _ in 0..6 {
                let lx = 2.0 + rand.next_f64() * 8.0;
                let ly = 8.0 + rand.next_f64() * 28.0;
                let la = -0.6 + rand.next_f64();
                leaf(&mut p.back, lx, ly, 7.0, la, ramp::LEAF);
            }
            cat(
                p,
                f,
                CatOpts {
                    coat: "emerald",
                    x: 21.0,
                    head: CatHeadOpts { mood: "roar", tufts: Tufts::Line, ..Default::default() },
                    ..Default::default()
                },
            );
            for d in [-1.0, 1.0] {
                let x = 20.0 + d * 11.0;
                let dy = if d > 0.0 { ff } else { -ff };
                solid(&mut p.s, &sh_e(x, 33.0 + dy, 4.4, 3.6), ramp::EMERALD, SolidOpts::default().no_spec());
                for i in [-3.0, 0.0, 3.0] {
                    dots(&mut p.s, hex(0xfffbe8), &[(x + i, 36.0 + dy), (x + i, 37.0 + dy)]);
                }
            }
            for i in 0..3 {
                let fi = i as f64;
                path(&mut p.front, hex(0xe4ff9a), &[(32.0 + fi * 3.0, 3.0 + fi * 2.0), (36.0 + fi * 2.0, 9.0 + fi * 3.0)]);
            }
            true
        }
        "olive_stalker" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "olive",
                    tail: false,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    behind: Some(Box::new(|s, _, _, _| cape(s, 20.0, 0.0, ramp::OLIVE, None))),
                    hat: Some(Box::new(|s, _, hx, hy| hood(s, hx, hy, ramp::OLIVE))),
                    ..Default::default()
                },
            );
            for d in [-1.0, 1.0] {
                let dy = if d > 0.0 { ff } else { 0.0 };
                sword(&mut p.s, 20.0 + d * 11.0, 32.0 - dy, 20.0 + d * 17.0, 15.0 - dy, ramp::LEAF, ramp::WOOD, 3.6);
                solid(&mut p.s, &sh_e(20.0 + d * 10.0, 33.0 - dy, 2.8, 2.4), ramp::OLIVE, SolidOpts::default().no_spec().depth(1));
            }
            sparkle(Some(&mut p.light), &mut p.front, 4.0, 16.0 + ff, 1, hex(0xe4ff9a));
            true
        }
        "sourdough_golem" => {
            let y = ff;
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 6.0, 37.0, 5.0, 3.6), ramp::DOUGH, SolidOpts::default());
                solid(&mut p.s, &sh_e(20.0 + d * 12.4, 23.0 + y, 5.0, 5.6), ramp::DOUGH, SolidOpts::default());
                solid(&mut p.s, &sh_e(20.0 + d * 14.0, 31.0 + y, 4.4, 4.2), ramp::CRUST, SolidOpts::default());
            }
            solid(&mut p.s, &sh_e(20.0, 27.0 + y, 10.0, 9.4), ramp::DOUGH, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_e(20.0, 13.0 + y, 8.0, 6.8), ramp::DOUGH, SolidOpts::default().depth(2));
            path(&mut p.s, ramp::DOUGH[1], &[(15.0, 9.0 + y), (19.0, 7.0 + y), (24.0, 9.0 + y)]);
            path(&mut p.s, ramp::DOUGH[0], &[(12.0, 26.0 + y), (14.0, 29.0 + y), (13.0, 33.0 + y)]);
            path(&mut p.s, ramp::DOUGH[0], &[(27.0, 23.0 + y), (25.0, 27.0 + y), (28.0, 30.0 + y)]);
            for x in [14.0, 23.0] {
                fill(&mut p.s, &sh_r(x, 12.0 + y, 4.0, 3.0), INK);
                fill(&mut p.s, &sh_r(x + 1.0, 12.0 + y, 2.0, 2.0), hex(0xa4ffb4));
                bloom(&mut p.light, x + 2.0, 13.0 + y, 3.0, hex(0x3cff6a));
            }
            path(&mut p.s, INK, &[(15.0, 17.0 + y), (17.0, 16.0 + y), (19.0, 18.0 + y), (21.0, 16.0 + y), (23.0, 18.0 + y), (25.0, 16.0 + y)]);
            for (a, b) in [
                ((20.0, 22.0), (16.0, 27.0)),
                ((16.0, 27.0), (20.0, 32.0)),
                ((20.0, 32.0), (24.0, 27.0)),
                ((24.0, 27.0), (20.0, 22.0)),
                ((20.0, 22.0), (20.0, 32.0)),
            ] {
                path(&mut p.s, hex(0x8cffa4), &[(a.0, a.1 + y), (b.0, b.1 + y)]);
            }
            bloom(&mut p.light, 20.0, 27.0 + y, 5.0, hex(0x2cd45a));
            leaf(&mut p.s, 9.0, 18.0 + y, 6.0, -2.4, ramp::LEAF);
            leaf(&mut p.s, 10.0, 18.0 + y, 5.0, -1.2, ramp::LEAF);
            for _ in 0..16 {
                let x = 10 + (rand.next_f64() * 20.0).floor() as i32;
                let yy = 9 + (rand.next_f64() * 28.0).floor() as i32;
                if p.s.get(x, yy) == ramp::DOUGH[2] {
                    p.s.set_i(x, yy, ramp::DOUGH[3]);
                }
            }
            true
        }
        "giant_doughball" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "gold",
                    y: 1.0,
                    tail: false,
                    head: CatHeadOpts { mood: "roar", ..Default::default() },
                    behind: Some(Box::new(move |s, _, _, _| {
                        for i in 0..14 {
                            let a = (i as f64) / 14.0 * TAU;
                            let pts = turn(20.0, 19.0 + ff, a, &[(8.0, -4.4), (18.0 + (i % 2) as f64, 0.0), (8.0, 4.4)]);
                            solid(s, &sh_p(&pts), ramp::CRUST, SolidOpts::default().no_spec().depth(1));
                        }
                        solid(s, &sh_e(20.0, 19.0 + ff, 14.0, 13.0), ramp::DRUID, SolidOpts::default().no_spec());
                    })),
                    ..Default::default()
                },
            );
            for (x, w) in [(1.0, 8.0), (31.0, 8.0)] {
                solid(&mut p.s, &sh_r(x, 34.0, w, 6.0), ramp::DOUGH, SolidOpts::default().no_spec().depth(1));
                solid(&mut p.s, &sh_p(&[(x - 1.0, 35.0), (x + w / 2.0, 29.0), (x + w + 1.0, 35.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
                fill(&mut p.s, &sh_r(x + 3.0, 36.0, 2.0, 2.0), hex(0xffe27a));
                bloom(&mut p.light, x + 4.0, 37.0, 2.0, hex(0xffb42a));
            }
            true
        }
        "extra_proofing" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 26.0, 19.0, hex(0x8aff6a), 0.65);
            solid(&mut p.s, &sh_u(vec![sh_e(20.0, 28.0 - ff * 0.5, 14.0, 10.0 + ff * 0.5), sh_r(7.0, 30.0, 26.0, 6.0)]), ramp::DOUGH, SolidOpts::default().depth(3));
            for x in [12.0, 19.0, 26.0] {
                path(&mut p.s, ramp::CRUST[2], &[(x, 21.0), (x + 3.0, 25.0), (x + 2.0, 30.0)]);
            }
            for x in [13.0, 20.0, 27.0] {
                path(&mut p.s, ramp::DOUGH[4], &[(x, 22.0), (x + 2.0, 25.0)]);
            }
            for (x, y, k) in [(8.0, 14.0, 1.0), (20.0, 9.0, 1.3), (32.0, 14.0, 1.0)] {
                solid(
                    &mut p.s,
                    &sh_p(&[
                        (x, y - 7.0 * k - ff),
                        (x + 5.0 * k, y - 1.0 - ff),
                        (x + 2.0, y - 1.0 - ff),
                        (x + 2.0, y + 5.0 - ff),
                        (x - 2.0, y + 5.0 - ff),
                        (x - 2.0, y - 1.0 - ff),
                        (x - 5.0 * k, y - 1.0 - ff),
                    ]),
                    ramp::LEAF,
                    SolidOpts::default().no_spec().depth(1),
                );
                bloom(&mut p.light, x, y - 2.0, 4.0, hex(0x5cff4a));
            }
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xd8ff9a)], [3.0, 3.0, 37.0, 36.0], f);
            true
        }
        "fresh_oregano" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 21.0, 18.0, hex(0x6aff7a), 0.7);
            for i in 0..17 {
                let t = (i as f64) / 17.0;
                let a = t * PI * 4.4 + ff * 0.28;
                let r = 4.0 + t * 14.0;
                leaf(&mut p.s, 20.0 + a.cos() * r, 21.0 + a.sin() * r * 0.86, 4.0 + t * 5.0, a + 1.9, ramp::LEAF);
            }
            solid(&mut p.s, &sh_c(20.0, 21.0, 4.0), [hex(0x2f9c3c), hex(0x8cf06a), hex(0xd4ffb4), hex(0xffffff), hex(0xffffff)], SolidOpts::default().depth(1));
            bloom(&mut p.light, 20.0, 21.0, 7.0, hex(0x8cff6a));
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 21.0, 2, hex(0xe4ffd0));
            motes(&mut p.light, &mut p.front, rand, 10, &[hex(0xeaffb0)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }

        // --- Truffle ---
        "alley_cat" => {
            glow(Some(&mut p.light), &mut p.back, 25.0, 20.0, 19.0, hex(0x9c54e8), 0.75);
            solid(
                &mut p.back,
                &sh_c(31.0, 9.0, 6.4),
                [hex(0x4c2c7c), hex(0x9c74d0), hex(0xd4b4f4), hex(0xf0dcff), hex(0xffffff)],
                SolidOpts::default().no_edge().no_spec().depth(1),
            );
            cat(
                p,
                f,
                CatOpts {
                    coat: "shadow",
                    x: 22.0,
                    head: CatHeadOpts { mood: "glow", jaw: Some("smile"), ..Default::default() },
                    ..Default::default()
                },
            );
            let slash_rmp = [hex(0x1a6a0c), hex(0x3cb41e), hex(0x72ea2c), hex(0xd4ff8a), hex(0xffffff)];
            for i in 0..3 {
                let fi = i as f64;
                let x = 3.0 + fi * 4.0;
                solid(&mut p.front, &sh_p(&[(x, 7.0 - fi), (x + 6.0, 16.0), (x + 9.0, 31.0 - fi + ff), (x + 4.0, 19.0)]), slash_rmp, SolidOpts::default().no_edge().no_spec().depth(1));
                bloom(&mut p.light, x + 5.0, 17.0, 2.4, hex(0x4aff1a));
            }
            true
        }
        "vamp_whiskers" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "vamp",
                    tail: false,
                    head: CatHeadOpts { mood: "fierce", jaw: Some("fangs"), ..Default::default() },
                    behind: Some(Box::new(move |s, _, _, _| {
                        bat_wings(s, 20.0, 18.0, ramp::VIOLET, 19.0, ff);
                        cape(s, 20.0, 0.0, ramp::VIOLET, Some(ramp::RED));
                    })),
                    body: Some(Box::new(|s, _, _, _| {
                        solid(s, &sh_c(20.0, 28.0, 2.6), ramp::GOLD, SolidOpts::default().no_spec());
                        dots(s, hex(0xff3a4a), &[(19.0, 27.0), (20.0, 28.0)]);
                    })),
                    ..Default::default()
                },
            );
            bloom(&mut p.light, 20.0, 28.0, 3.0, hex(0xff2a3a));
            true
        }
        "truffle_assassin" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "violet",
                    tail: false,
                    head: CatHeadOpts { mood: "fierce", ..Default::default() },
                    behind: Some(Box::new(|s, _, _, _| cape(s, 20.0, 0.0, ramp::MAGIC, None))),
                    hat: Some(Box::new(|s, _, hx, hy| hood(s, hx, hy, ramp::MAGIC))),
                    ..Default::default()
                },
            );
            fill(&mut p.s, &sh_p(&[(12.0, 22.0 + ff), (28.0, 22.0 + ff), (25.0, 27.0 + ff), (15.0, 27.0 + ff)]), ramp::VIOLET[1]);
            line(&mut p.s, 12.0, 22.0 + ff, 27.0, 22.0 + ff, ramp::VIOLET[3]);
            let dag = [hex(0x2c0852), hex(0x8c34c8), hex(0xd482ff), hex(0xfae0ff), hex(0xffffff)];
            for d in [-1.0, 1.0] {
                sword(&mut p.s, 20.0 + d * 10.0, 33.0, 20.0 + d * 17.0, 19.0, dag, ramp::VIOLET, 3.4);
                glow(Some(&mut p.light), &mut p.back, 20.0 + d * 14.0, 25.0, 7.0, hex(0xe85aff), 0.7);
            }
            sparkle(Some(&mut p.light), &mut p.front, 36.0, 19.0 + ff, 2, hex(0xf0b4ff));
            true
        }
        "ash_necro" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "ash",
                    x: 17.0,
                    y: 3.0,
                    tail: false,
                    head: CatHeadOpts { mood: "glow", jaw: Some("calm"), ..Default::default() },
                    behind: Some(Box::new(|s, _, _, _| cape(s, 17.0, 3.0, ramp::VIOLET, None))),
                    hat: Some(Box::new(|s, lt, hx, hy| skull(lt, s, hx, hy - 11.0, hex(0xc46aff), ramp::WHITE))),
                    ..Default::default()
                },
            );
            glow(Some(&mut p.light), &mut p.back, 32.0, 14.0, 9.0, hex(0x7affb0), 0.75);
            path(&mut p.back, hex(0x7ae8b4), &[(34.0, 32.0), (30.0, 27.0), (35.0, 23.0), (32.0, 19.0 - ff)]);
            skull(
                &mut p.light,
                &mut p.s,
                32.0,
                12.0 - ff,
                hex(0xd4ff4a),
                [hex(0x0e4c38), hex(0x4cb488), hex(0xa8f4c8), hex(0xeafff2), hex(0xffffff)],
            );
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xa8ffc8), hex(0xd08aff)], [3.0, 3.0, 38.0, 34.0], f);
            true
        }
        "charred_hex" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 20.0, 19.0, hex(0xb44aff), 0.75);
            fill(&mut p.s, &sh_cut(sh_c(20.0, 20.0, 16.0), sh_c(20.0, 20.0, 14.4)), hex(0xe6a8ff));
            fill(&mut p.s, &sh_cut(sh_c(20.0, 20.0, 12.4), sh_c(20.0, 20.0, 11.4)), hex(0xa85ae0));
            for spin in [0.0, PI / 3.0] {
                let pts: Vec<(f64, f64)> = [0, 1, 2, 0]
                    .into_iter()
                    .map(|i| {
                        let a = spin - FRAC_PI_2 + (i as f64) * TAU / 3.0;
                        (20.0 + a.cos() * 12.0, 20.0 + a.sin() * 12.0)
                    })
                    .collect();
                path(&mut p.s, hex(0xd488ff), &pts);
            }
            for i in 0..6 {
                let a = (i as f64) / 6.0 * TAU + ff * 0.35;
                let x = js_round(20.0 + a.cos() * 15.0) as f64;
                let y = js_round(20.0 + a.sin() * 15.0) as f64;
                solid(&mut p.s, &sh_c(x + 0.5, y + 0.5, 2.2), ramp::MAGIC, SolidOpts::default().no_spec().depth(1));
                p.s.set(x, y, hex(0xffffff));
            }
            solid(
                &mut p.s,
                &sh_c(20.0, 20.0, 6.4 + ff * 0.4),
                [hex(0x4c0220), hex(0xa8103c), hex(0xe8205c), hex(0xff7a9c), hex(0xffd8e4)],
                SolidOpts::default().depth(2),
            );
            sparkle(Some(&mut p.light), &mut p.front, 18.0, 18.0, 1, hex(0xffd8e4));
            bloom(&mut p.light, 20.0, 20.0, 8.0, hex(0xff2a6a));
            motes(&mut p.light, &mut p.front, rand, 10, &[hex(0xe8a8ff), hex(0xff7aa8)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }
        "oven_ash_nova" => {
            rays(&mut p.bg, 20.0, 20.0, 16.0, hex(0xc86aff), 0.6, ff * 0.16);
            glow(Some(&mut p.light), &mut p.back, 20.0, 20.0, 20.0, hex(0xa83cff), 0.9);
            solid(&mut p.s, &sh_c(20.0, 20.0, 13.0 + ff * 0.6), ramp::MAGIC, SolidOpts::default().depth(3).no_spec());
            solid(
                &mut p.s,
                &sh_c(20.0, 20.0, 10.0),
                [hex(0x000000), hex(0x05020a), hex(0x150826), hex(0x2c1446), hex(0x4c2a6c)],
                SolidOpts::default().no_edge().depth(3),
            );
            each(&mut p.s, &sh_cut(sh_c(20.0, 20.0, 10.0), sh_c(21.4, 21.4, 10.0)), |l, x, y| {
                l.set_i(x, y, hex(0xfadcff));
            });
            bloom(&mut p.light, 14.0, 14.0, 6.0, hex(0xe49aff));
            for i in 0..30 {
                let x = (rand.next_f64() * 38.0).floor();
                let y = (rand.next_f64() * 38.0).floor() - if i % 2 != 0 { ff } else { 0.0 };
                line(&mut p.front, x, y, x + 1.0, y, if i % 3 != 0 { hex(0x1c0e24) } else { hex(0xff9ae8) });
            }
            true
        }
        "midnight_snack" => {
            glow(Some(&mut p.light), &mut p.back, 9.0, 10.0, 11.0, hex(0xffe9a8), 0.75);
            solid(&mut p.s, &sh_cut(sh_c(9.0, 9.0, 7.0), sh_c(12.6, 7.0, 6.0)), ramp::CHEESE, SolidOpts::default().depth(1));
            glow(Some(&mut p.light), &mut p.back, 25.0, 27.0, 14.0, hex(0xff2a5a), 0.75);
            slice(&mut p.s, 24.0, 25.0 - ff, 15.0, -0.42);
            fill(&mut p.s, &sh_r(31.0, 33.0 - ff, 2.0, 4.0), hex(0xe8143c));
            p.s.set(31.0, 38.0 + ff, hex(0xff5a74));
            sparkle(Some(&mut p.light), &mut p.front, 33.0, 8.0 + ff, 2, hex(0xffe9a8));
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xff7a9a), hex(0xfff0a8)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }

        // --- Oven Frost ---
        "dough_acrobat" => {
            streaks(&mut p.back, hex(0xe4faff), &[(24.0, 0.0 - ff, 8.0), (31.0, 1.0, 5.0 + ff), (11.0, 31.0 + ff, 37.0)]);
            cat(
                p,
                f,
                CatOpts {
                    coat: "frost",
                    y: -3.0,
                    lean: 1.0,
                    tail: false,
                    behind: Some(Box::new(move |s, _, _, _| feather_wings(s, 20.0, 21.0, ramp::WHITE, 17.0, f))),
                    hat: Some(Box::new(|s, _, hx, hy| goggles(s, hx, hy, ramp::STEEL, ramp::FIRE))),
                    ..Default::default()
                },
            );
            pizza(&mut p.s, 20.0, 35.0 + ff, 15.0, 0.3);
            true
        }
        "freezer_lynx" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "frost",
                    x: 17.0,
                    head: CatHeadOpts { mood: "roar", tufts: Tufts::Line, ..Default::default() },
                    behind: Some(Box::new(|s, _, _, _| {
                        for i in 0..5 {
                            let fi = i as f64;
                            crystal(s, 17.0 + (fi - 2.0) * 4.4, 25.0, 5.0, 17.0 - (fi - 2.0).abs() * 3.0, (fi - 2.0) * 0.46, ramp::ICE);
                        }
                    })),
                    ..Default::default()
                },
            );
            let cone = sh_p(&[(19.0, 24.0 + ff), (40.0, 19.0), (40.0, 37.0)]);
            fill(&mut p.back, &cone, hex(0x8cdcf8));
            each(&mut p.back, &cone, |l, x, y| {
                if bayer(x, y) > 0.5 {
                    l.set_i(x, y, hex(0xc8f4ff));
                }
            });
            for (x, y, h, a) in [(28.0, 28.0, 6.0, 1.9), (33.0, 24.0, 7.0, 1.6), (34.0, 33.0, 8.0, 2.1), (38.0, 28.0, 6.0, 1.8)] {
                crystal(&mut p.front, x, y, 4.0, h, a, ramp::ICE);
            }
            bloom(&mut p.light, 31.0, 28.0, 6.0, hex(0x8ce4ff));
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xffffff), hex(0xbdf2ff)], [24.0, 12.0, 39.0, 38.0], f);
            true
        }
        "sphinx_chef" => {
            cat(
                p,
                f,
                CatOpts {
                    coat: "royal",
                    y: 2.0,
                    tail: false,
                    hat: Some(Box::new(|s, _, hx, hy| toque(s, hx, hy))),
                    behind: Some(Box::new(move |s, _, _, _| feather_wings(s, 20.0, 24.0, ramp::GOLD, 19.0, f))),
                    body: Some(Box::new(|s, _, _, _| {
                        path(s, ramp::GOLD[3], &[(14.0, 27.0), (17.0, 30.0), (20.0, 31.0), (23.0, 30.0), (26.0, 27.0)]);
                        solid(s, &sh_c(20.0, 32.0, 2.4), ramp::ICE, SolidOpts::default().no_spec());
                    })),
                    ..Default::default()
                },
            );
            bloom(&mut p.light, 20.0, 32.0, 3.0, hex(0x2ab4ff));
            sparkle(Some(&mut p.light), &mut p.front, 5.0, 8.0 + ff, 2, hex(0xfff0a0));
            sparkle(Some(&mut p.light), &mut p.front, 35.0, 33.0 - ff, 2, hex(0xbdeaff));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xfff0a0), hex(0xbdeaff)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }
        "recipe_scroll" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 21.0, 19.0, hex(0x4ad8ff), 0.7);
            solid(&mut p.s, &sh_p(&[(10.0, 9.0), (30.0, 8.0), (29.0, 20.0), (31.0, 33.0), (10.0, 34.0), (11.0, 21.0)]), ramp::DOUGH, SolidOpts::default().depth(3).no_spec());
            for y in [8.0, 34.0] {
                solid(&mut p.s, &sh_l(5.0, &[(8.0, y), (32.0, y)]), ramp::CRUST, SolidOpts::default().depth(1));
                for x in [6.0, 34.0] {
                    solid(&mut p.s, &sh_e(x, y, 2.0, 3.0), ramp::GOLD, SolidOpts::default().no_spec());
                }
            }
            for row in 0..5 {
                let lim = if row % 2 != 0 { 25 } else { 28 };
                let mut x = 13;
                while x < lim {
                    let y = 14 + row * 4;
                    let color = if (x + row + f as i32) % 5 == 0 { hex(0x5ce4ff) } else { hex(0x1678b4) };
                    let dy = if (x + row) % 3 == 0 { 1.0 } else { 0.0 };
                    dots(&mut p.s, color, &[(x as f64, y as f64), ((x + 1) as f64, y as f64 + dy)]);
                    x += 3;
                }
            }
            bloom(&mut p.light, 20.0, 21.0, 8.0, hex(0x1c8cc8));
            motes(&mut p.light, &mut p.front, rand, 10, &[hex(0xbdf4ff), hex(0xffffff)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }
        "peel_bounce" => {
            for i in 0..4 {
                let fi = i as f64;
                let col = if i % 2 != 0 { hex(0xa8e4ff) } else { hex(0xe8faff) };
                path(
                    &mut p.back,
                    col,
                    &[
                        (2.0 + fi * 2.0, 33.0 - fi * 5.0),
                        (12.0 + fi * 2.0, 29.0 - fi * 6.0 - ff),
                        (24.0 + fi, 31.0 - fi * 6.0),
                        (37.0, 23.0 - fi * 5.0 + ff),
                    ],
                );
            }
            solid(&mut p.s, &sh_l(3.2, &[(2.0, 38.0), (16.0, 28.0)]), ramp::WOOD, SolidOpts::default().no_spec().depth(1));
            let paddle = turn(23.0, 25.0, -0.64, &[(-9.0, -6.0), (-2.0, -9.0), (9.0, -8.0), (11.0, 0.0), (9.0, 8.0), (-2.0, 9.0), (-9.0, 6.0)]);
            solid(&mut p.s, &sh_p(&paddle), ramp::CRUST, SolidOpts::default().depth(2));
            for dy in [-4.0, 0.0, 4.0] {
                let gr = turn(23.0, 25.0, -0.64, &[(-5.0, dy), (8.0, dy)]);
                path(&mut p.s, ramp::CRUST[1], &gr);
            }
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_c(29.0 + d * 5.0, 6.0 - ff, 3.0), ramp::RAT, SolidOpts::default().no_spec());
            }
            solid(&mut p.s, &sh_e(29.0, 11.0 - ff, 6.0, 5.4), ramp::RAT, SolidOpts::default());
            eyes(&mut p.light, &mut p.s, 29.0, 8.0 - ff, INK, "dizzy", 1);
            fill(&mut p.s, &sh_r(28.0, 13.0 - ff, 2.0, 2.0), ramp::PINK[2]);
            sparkle(Some(&mut p.light), &mut p.front, 19.0, 6.0 + ff, 1, hex(0xfff6a0));
            sparkle(Some(&mut p.light), &mut p.front, 37.0, 15.0 - ff, 1, hex(0xfff6a0));
            motes(&mut p.light, &mut p.front, rand, 6, &[hex(0xffffff), hex(0xbdeaff)], [5.0, 5.0, 36.0, 20.0], f);
            true
        }
        "deep_chill" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 26.0, 19.0, hex(0xbdf2ff), 0.75);
            for (x, w, h, a) in [
                (7.0, 8.0, 17.0, -0.34),
                (33.0, 8.0, 18.0, 0.34),
                (13.0, 8.0, 23.0, -0.13),
                (28.0, 8.0, 22.0, 0.15),
                (20.0, 11.0, 31.0, 0.0),
                (17.0, 6.0, 13.0, -0.52),
                (24.0, 6.0, 14.0, 0.5),
            ] {
                crystal(&mut p.s, x, 39.0, w, h, a, ramp::ICE);
            }
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 9.0, 3 - f as i32, hex(0xffffff));
            sparkle(Some(&mut p.light), &mut p.front, 11.0, 18.0, 1 + f as i32, hex(0xbdeaff));
            sparkle(Some(&mut p.light), &mut p.front, 30.0, 20.0, 2 - f as i32, hex(0xbdeaff));
            bloom(&mut p.light, 20.0, 18.0, 6.0, hex(0x8ce4ff));
            motes(&mut p.light, &mut p.front, rand, 14, &[hex(0xffffff), hex(0x9ee6ff)], [2.0, 2.0, 38.0, 38.0], f);
            true
        }
        "twin_slice" => {
            mirror(p, 11.0, f);
            mirror(p, 29.0, 1 - f);
            sparkle(Some(&mut p.light), &mut p.front, 20.0, 20.0, 4 - f as i32, hex(0xbdeaff));
            motes(&mut p.light, &mut p.front, rand, 8, &[hex(0xffffff), hex(0xfff0a0)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }

        // --- Cast Iron ---
        "delivery_kitten" => {
            streaks(&mut p.back, hex(0xffe296), &[(14.0, 0.0 - ff, 6.0), (20.0, 0.0, 4.0 + ff), (26.0, 1.0 - ff, 5.0)]);
            cat(
                p,
                f,
                CatOpts {
                    coat: "iron",
                    x: 16.0,
                    y: -1.0,
                    tail: false,
                    head: CatHeadOpts { mood: "cute", ..Default::default() },
                    hat: Some(Box::new(|s, _, x, y| {
                        solid(s, &sh_cut(sh_e(x, y - 4.0, 11.0, 8.4), sh_r(x - 12.0, y - 3.0, 24.0, 10.0)), ramp::RED, SolidOpts::default().depth(2));
                        fill(s, &sh_r(x - 1.0, y - 12.0, 2.0, 9.0), ramp::WHITE[3]);
                    })),
                    ..Default::default()
                },
            );
            solid(&mut p.s, &sh_r(24.0, 22.0, 15.0, 11.0), ramp::RED, SolidOpts::default().depth(2).no_spec());
            solid(&mut p.s, &sh_r(24.0, 20.0, 15.0, 3.0), ramp::DOUGH, SolidOpts::default().no_spec().depth(1));
            pizza(&mut p.s, 31.5, 28.0, 4.0, 1.0);
            steam(&mut p.front, 31.0, 18.0, f);
            solid(&mut p.s, &sh_p(&[(5.0, 33.0), (28.0, 32.0), (34.0, 35.0), (31.0, 38.0), (7.0, 38.0)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            for x in [8.0, 30.0] {
                solid(&mut p.s, &sh_c(x, 38.0, 3.6), ramp::BLACK, SolidOpts::default().no_spec());
                fill(&mut p.s, &sh_c(x, 38.0, 1.4), ramp::STEEL[3]);
                p.s.set(x + if f != 0 { 2.0 } else { -2.0 }, 38.0, ramp::STEEL[2]);
            }
            true
        }
        "garlic_wall" => {
            cat_head(p, 20.0, 15.0 + ff, "iron", CatHeadOpts { mood: "calm", whiskers: false, ..Default::default() });
            for row in 0..3 {
                let count = if row % 2 != 0 { 4 } else { 5 };
                for i in 0..count {
                    let x = (if row % 2 != 0 { 7.0 } else { 3.0 }) + i as f64 * 8.6;
                    let y = 23.0 + row as f64 * 6.6;
                    solid(&mut p.s, &sh_e(x, y, 5.2, 4.2), ramp::CRUST, SolidOpts::default().depth(1));
                    path(&mut p.s, ramp::CRUST[1], &[(x - 3.0, y + 1.0), (x - 1.0, y - 2.0), (x + 2.0, y - 1.0), (x + 1.0, y + 1.0), (x - 1.0, y)]);
                    dots(&mut p.s, ramp::LEAF[3], &[(x - 2.0, y - 2.0), (x + 2.0, y + 2.0)]);
                    p.s.set(x + 3.0, y - 1.0, hex(0xfff6d8));
                }
            }
            for d in [-1.0, 1.0] {
                solid(&mut p.s, &sh_e(20.0 + d * 6.0, 20.0, 3.4, 2.4), ramp::IRON, SolidOpts::default().no_spec().depth(1));
                p.s.set(20.0 + d * 5.0, 21.0, ramp::IRON[1]);
            }
            true
        }
        "cast_iron_pan" => {
            glow(Some(&mut p.light), &mut p.back, 18.0, 22.0, 19.0, hex(0xffd23c), 0.65);
            skillet(&mut p.s, 18.0, 24.0, 13.0, -0.55, 1.0);
            bolt(&mut p.light, &mut p.s, 20.0, 6.0 + ff, 1.4);
            let arc_col = if f != 0 { hex(0xffffff) } else { hex(0xfff29a) };
            path(&mut p.front, arc_col, &[(9.0, 15.0), (6.0, 13.0), (8.0, 10.0), (3.0, 7.0)]);
            path(&mut p.front, arc_col, &[(27.0, 29.0), (32.0, 31.0), (30.0, 34.0), (37.0, 37.0)]);
            path(&mut p.front, arc_col, &[(26.0, 13.0), (31.0, 11.0), (29.0, 8.0), (34.0, 4.0)]);
            motes(&mut p.light, &mut p.front, rand, 9, &[hex(0xfff6b0), hex(0xffb62a)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }
        "golden_cutter" => {
            glow(Some(&mut p.light), &mut p.back, 16.0, 17.0, 19.0, hex(0xffc83c), 0.65);
            solid(&mut p.s, &sh_c(16.0, 17.0, 13.0), ramp::STEEL, SolidOpts::default().depth(3));
            solid(&mut p.s, &sh_c(16.0, 17.0, 10.4), ramp::GOLD, SolidOpts::default().no_spec().depth(2));
            for i in 0..6 {
                let a = (i as f64) / 6.0 * TAU + ff * 0.52;
                line(&mut p.s, 16.0 + a.cos() * 4.0, 17.0 + a.sin() * 4.0, 16.0 + a.cos() * 9.0, 17.0 + a.sin() * 9.0, ramp::GOLD[1]);
            }
            solid(&mut p.s, &sh_l(4.2, &[(16.0, 17.0), (27.0, 28.0)]), ramp::STEEL, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_l(6.4, &[(27.0, 28.0), (36.0, 36.0)]), ramp::WOOD, SolidOpts::default().depth(2));
            for t in [0.0, 3.0] {
                line(&mut p.s, 28.0 + t, 31.0 + t, 31.0 + t, 28.0 + t, ramp::GOLD[3]);
            }
            solid(&mut p.s, &sh_c(16.0, 17.0, 3.0), ramp::STEEL, SolidOpts::default().no_spec());
            p.s.set(15.0, 16.0, hex(0xffffff));
            path(&mut p.front, hex(0xfff8c8), &[(2.0, 14.0), (3.0, 9.0), (7.0, 4.0), (12.0, 2.0)]);
            coin(&mut p.s, 33.0, 8.0 - ff, 3.4);
            coin(&mut p.s, 36.0, 18.0 + ff, 2.6);
            coin(&mut p.s, 7.0, 35.0 - ff, 3.0);
            sparkle(Some(&mut p.light), &mut p.front, 10.0, 11.0, 2 - f as i32, hex(0xfff6cc));
            motes(&mut p.light, &mut p.front, rand, 7, &[hex(0xfff6b0)], [3.0, 3.0, 37.0, 37.0], f);
            true
        }

        // --- Curses & Tokens ---
        "burnt_crust" => {
            for (x, y, r) in [(13.0, 12.0, 2.4), (22.0, 8.0, 3.2), (28.0, 13.0, 2.0)] {
                glow(Some(&mut p.light), &mut p.back, x + ff, y - ff * 2.0, r * 2.2, hex(0x8a7c90), 0.55);
            }
            slice(&mut p.s, 20.0, 24.0, 20.0, 0.12);
            each(&mut p.s, &sh_c(20.0, 24.0, 17.0), |l, x, y| {
                if l.get(x, y) != TRANSPARENT {
                    let c = if rand.next_f64() > 0.9 { hex(0x8c8088) } else { hex(0x140a0a) };
                    let t = 0.8 + rand.next_f64() * 0.14;
                    l.blend(x as f64, y as f64, c, t);
                }
            });
            for (x, y) in [(15, 18), (24, 22), (19, 28), (22, 15)] {
                let c = if (x + f as i32) % 2 != 0 { ramp::FIRE[2] } else { ramp::FIRE[3] };
                dots(&mut p.s, c, &[(x as f64, y as f64), ((x + 1) as f64, y as f64)]);
                bloom(&mut p.light, x as f64, y as f64, 2.0, hex(0xff6a14));
            }
            for d in [-1.0, 1.0] {
                fill(&mut p.s, &sh_r(20.0 + d * 4.0 - 1.0, 19.0 + ff, 3.0, 2.0), hex(0xfff0c0));
                p.s.set(20.0 + d * 4.0, 20.0 + ff, INK);
            }
            line(&mut p.s, 17.0, 25.0 + ff, 22.0, 25.0 + ff, hex(0xfff0c0));
            true
        }
        "moldy_dough" => {
            for (x, y) in [(8.0, 14.0), (31.0, 10.0), (34.0, 22.0)] {
                glow(Some(&mut p.light), &mut p.back, x, y - ff * 2.0, 6.0, hex(0x8ccc3a), 0.6);
            }
            blob(
                &mut p.s,
                f,
                ramp::DOUGH,
                &[(8.0, 34.0), (7.0, 25.0), (11.0, 18.0), (18.0, 15.0), (27.0, 16.0), (32.0, 23.0), (33.0, 33.0), (27.0, 38.0), (14.0, 38.0)],
            );
            for (x, y, r) in [(13.0, 23.0, 3.0), (28.0, 28.0, 3.4), (22.0, 19.0, 2.0), (16.0, 34.0, 2.2)] {
                let dy = if f != 0 && x > 20.0 { 1.0 } else { 0.0 };
                solid(&mut p.s, &sh_e(x, y + dy, r, r * 0.8), ramp::OLIVE, SolidOpts::default().no_spec().depth(1));
                dots(&mut p.s, ramp::OLIVE[4], &[(x - 1.0, y - 1.0)]);
            }
            eyes(&mut p.light, &mut p.s, 21.0, 25.0 + ff, hex(0xcaff4a), "glow", 1);
            path(&mut p.s, INK, &[(17.0, 33.0 + ff), (19.0, 31.0 + ff), (21.0, 33.0 + ff), (23.0, 31.0 + ff), (25.0, 33.0 + ff)]);
            for x in [6.0, 35.0] {
                leaf(&mut p.s, x, 37.0 - ff, 4.0, if x < 20.0 { -1.3 } else { -1.9 }, ramp::OLIVE);
            }
            true
        }
        "grease_fire" => {
            for i in 0..6 {
                let fi = i as f64;
                flame(Some(&mut p.light), &mut p.back, 9.0 + fi * 4.4, 30.0, 7.0, 22.0 - (fi - 2.5).abs() * 4.0, (f + i as u8) % 2, 0.0);
            }
            skillet(&mut p.s, 19.0, 31.0, 13.0, 0.1, 0.42);
            flame(Some(&mut p.light), &mut p.s, 15.0, 31.0, 7.0, 13.0, f, 0.0);
            flame(Some(&mut p.light), &mut p.s, 23.0, 32.0, 8.0, 17.0, 1 - f, 0.0);
            for (x, y) in [(7.0, 9.0), (32.0, 7.0), (28.0, 15.0)] {
                sparkle(Some(&mut p.light), &mut p.s, x, y - ff, 1, hex(0xffd45a));
            }
            true
        }
        "unpaid_invoice" => {
            glow(Some(&mut p.light), &mut p.back, 20.0, 20.0, 19.0, hex(0xc02a3a), 0.45);
            let y = ff;
            solid(
                &mut p.s,
                &sh_p(&[
                    (10.0, 5.0 + y), (30.0, 7.0 + y), (29.0, 34.0 + y), (27.0, 32.0 + y),
                    (24.0, 35.0 + y), (21.0, 32.0 + y), (18.0, 35.0 + y), (15.0, 32.0 + y),
                    (12.0, 35.0 + y), (9.0, 33.0 + y),
                ]),
                ramp::CREAM,
                SolidOpts::default().depth(2).no_spec(),
            );
            for row in [11.0, 15.0, 19.0] {
                line(&mut p.s, 13.0, row + y, 22.0, row + y, ramp::CREAM[1]);
                line(&mut p.s, 24.0, row + y, 26.0, row + y, ramp::CREAM[0]);
            }
            solid(&mut p.s, &sh_l(2.8, &[(12.0, 29.0 + y), (28.0, 21.0 + y)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            solid(&mut p.s, &sh_l(2.8, &[(13.0, 22.0 + y), (27.0, 30.0 + y)]), ramp::RED, SolidOpts::default().no_spec().depth(1));
            coin(&mut p.s, 33.0, 34.0 - ff * 2.0, 3.4);
            coin(&mut p.s, 6.0, 28.0 + ff * 2.0, 2.6);
            true
        }
        "kitten_slice" => {
            chef(p, f, 22.0, "cute");
            true
        }
        _ => false,
    }
}

/// 40x56 ornate card back.
pub fn card_back() -> (Layer, Layer) {
    let (w, h) = (40usize, 56usize);
    let mut s = Layer::new(w, h);
    let light = Layer::new(w, h);
    let wf = w as f64;
    let hf = h as f64;
    gradient(
        &mut s,
        &sh_r(0.0, 0.0, wf, hf),
        &[hex(0x7c2818), hex(0x591812), hex(0x3c0c0c), hex(0x260609)],
        |x, y| (x + y) / (wf + hf),
    );
    each(&mut s, &sh_r(0.0, 0.0, wf, hf), |l, x, y| {
        if (x + y) % 6 == 0 || (x - y + 120) % 6 == 0 {
            l.blend(x as f64, y as f64, hex(0xffb45a), 0.2);
        }
    });
    for (inset, color) in [
        (0.0, INK),
        (1.0, ramp::GOLD[1]),
        (2.0, ramp::GOLD[3]),
        (3.0, ramp::GOLD[1]),
        (4.0, INK),
        (6.0, ramp::GOLD[2]),
    ] {
        let ring = sh_cut(
            sh_r(inset, inset, wf - inset * 2.0, hf - inset * 2.0),
            sh_r(inset + 1.0, inset + 1.0, wf - inset * 2.0 - 2.0, hf - inset * 2.0 - 2.0),
        );
        each(&mut s, &ring, |l, x, y| l.set_i(x, y, color));
    }
    rays(&mut s, 20.0, 28.0, 16.0, hex(0xffc86a), 0.22, 0.0);
    solid(&mut s, &sh_c(20.0, 28.0, 13.4), ramp::GOLD, SolidOpts::default().depth(2));
    solid(&mut s, &sh_c(20.0, 28.0, 11.0), ramp::LEATHER, SolidOpts::default().depth(2).no_spec());
    pizza(&mut s, 20.0, 28.0, 9.0, 1.0);
    for i in 0..8 {
        let a = (i as f64) / 8.0 * TAU + PI / 8.0;
        solid(&mut s, &sh_c(20.0 + a.cos() * 12.4, 28.0 + a.sin() * 12.4, 1.2), ramp::RED, SolidOpts::default().no_spec().depth(1));
    }
    for (x, y) in [(4.0, 4.0), (36.0, 4.0), (4.0, 52.0), (36.0, 52.0)] {
        solid(&mut s, &sh_c(x, y, 3.0), ramp::GOLD, SolidOpts::default().no_spec());
        fill(&mut s, &sh_r(x - 1.0, y - 1.0, 2.0, 2.0), ramp::ICE[2]);
        s.set(x - 1.0, y - 1.0, hex(0xffffff));
    }
    (s, light)
}

/// 33x45 booster pack (`index = 0` standard red/gold, `index = 1` holo violet).
pub fn booster_pack(index: u8, f: u8) -> (Layer, Layer) {
    let (w, h) = (33usize, 45usize);
    let mut s = Layer::new(w, h);
    let mut light = Layer::new(w, h);
    let wf = w as f64;
    let hf = h as f64;
    let ff = f as f64;
    let foil: Ramp = if index != 0 {
        [hex(0x2c0a5c), hex(0x58168e), hex(0x9c3cda), hex(0xd482ff), hex(0xff7ac8)]
    } else {
        [hex(0x5c0e08), hex(0xa8280c), hex(0xe0641a), hex(0xffb02a), hex(0xffe47a)]
    };
    gradient(
        &mut s,
        &sh_r(0.0, 0.0, wf, hf),
        &[foil[1], foil[3], foil[2], foil[1], foil[0], foil[2], foil[4], foil[1]],
        |x, y| (x + y) / (wf + hf),
    );
    rays(&mut s, 16.5, 21.0, 14.0, hex(0xffffff), 0.2, ff * 0.2);
    solid(&mut s, &sh_c(16.5, 21.0, 11.4), ramp::GOLD, SolidOpts::default().depth(2));
    solid(&mut s, &sh_c(16.5, 21.0, 9.0), if index != 0 { ramp::VIOLET } else { ramp::LEATHER }, SolidOpts::default().depth(2).no_spec());
    if index != 0 {
        glow(Some(&mut light), &mut s, 16.5, 21.0, 10.0, hex(0xe88aff), 0.7);
        for (x, y, r) in [(16.0, 20.0, 6), (21.0, 16.0, 2), (11.0, 25.0, 2)] {
            sparkle(Some(&mut light), &mut s, x, y, r - f as i32, hex(0xf4c4ff));
        }
    } else {
        pizza(&mut s, 16.5, 21.0, 7.4, 1.0);
    }
    for y in [0.0, hf - 5.0] {
        solid(&mut s, &sh_r(0.0, y, wf, 5.0), ramp::GOLD, SolidOpts::default().no_edge().no_spec().depth(1));
        let mut x = 1;
        while x < w {
            line(&mut s, x as f64, y + 1.0, x as f64, y + 3.0, ramp::GOLD[1]);
            x += 3;
        }
    }
    line(&mut s, 2.0, 36.0, 25.0, 6.0, mix(foil[4], hex(0xffffff), 0.5));
    for (x, y) in [(5.0, 9.0), (27.0, 33.0), (28.0, 10.0)] {
        sparkle(Some(&mut light), &mut s, x, y, 1, hex(0xfff6c0));
    }
    (s, light)
}
