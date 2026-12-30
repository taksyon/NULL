//! The second floor: laboratories, cells, the consent room and Project NULL: what stands where.
use super::*;
use crate::clutter::{put, Piece::*};
use crate::level::Circuit;
use gear::lamp;

/// Directions for `put`: where the front of a thing looks.
const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;

pub fn change(l: &mut Level) {
    gear::build(l);
    light(l);
}

/// Few lamps, each for somebody who works below it, and dark in between.
fn light(l: &mut Level) {
    let y = FLOOR[2];
    let c = Circuit::Labs;
    let theatre = [-18., 18., -46., -34.];
    let high = y + 4.6 - HANG;
    // Tubes over the ways, half of them at their end.
    for (x, z, power, flicker) in [(-13.5, -42.9, 0.75, 0.), (4.6, -42.9, 0.62, 0.), (13.6, -43.4, 0.42, 37.), (14.3, -39.4, 1.0, 0.)] {
        l.lamps.push(lamp(c, V(x, high, z), 0xdcefe9, 8., power, Form::Tube, flicker, y, theatre));
    }
    for (x, z) in [(-4.5, -43.), (-13.5, -36.4), (4.5, -36.4)] {
        l.dead.push(lamp(c, V(x, high, z), 0xdcefe9, 8., 1., Form::Tube, 0., y, theatre));
    }
    let glow = |p: V, color, reach, power| lamp(c, p, color, reach, power, Form::Glow, 0., y, theatre);
    for unit in gear::UNITS.iter().filter(|u| u.at.1 == y) {
        match unit.what {
            // The dish above the chair. Warm, because it has to show the colour of skin.
            gear::Gear::Couch(state) if gear::theatre_lamp(state) => {
                l.lamps.push(glow(unit.at(0.03, 1.94, -0.40), 0xffe6c8, 4.6, 1.5));
            }
            gear::Gear::Counter { plan, shelf: true } => {
                let w = plan.len() as f32 * gear::MODULE;
                let mut u = -w * 0.5 + 1.0;
                let mut i = 0;
                while u + 0.7 < w * 0.5 {
                    if gear::shelf_lamp(unit.at, i) {
                        l.lamps.push(glow(unit.at(u, 1.43, -0.10), 0xdff0dc, 2.6, 0.75));
                    }
                    u += 1.8;
                    i += 1;
                }
            }
            gear::Gear::Hood => l.lamps.push(glow(unit.at(0., 1.94, 0.24), 0xd8f2dc, 3.4, 0.7)),
            gear::Gear::Fridge => {
                let mut shine = glow(unit.at(0., 1.75, 0.50), 0xc4dcf4, 3.2, 0.5);
                if unit.at.2 < -62. {
                    (shine.min, shine.max) = (V(-4., y, -70.), V(6., y + 4.6, -62.));
                }
                l.lamps.push(shine);
            }
            gear::Gear::Ring => l.lamps.push(glow(unit.at(0., 1.40, 0.62), 0xa9dcea, 3.0, 0.6)),
            gear::Gear::Console => l.lamps.push(glow(unit.at(-0.2, 1.42, 0.30), 0x86c0e8, 2.6, 0.2)),
            // Over the door of a cell, day and night. The one of Project NULL is an emergency light.
            gear::Gear::Bulkhead(color) => {
                let p = unit.at(0., 2.72, 0.20);
                let (room, power) = if p.2 < -62. {
                    ([-12., -4., -70., -62.], 0.34)
                } else {
                    let north = ((p.2 + 58.) / 4.).floor() * 4. - 58.;
                    ([-18., -12., north, north + 4.], 0.72)
                };
                l.lamps.push(lamp(c, p, color, 6.4, power, Form::Glow, 0., y, room));
            }
            gear::Gear::Tripod => {
                l.lamps.push(lamp(c, unit.at(0., 1.76, 0.14), 0xffd6a4, 7., 1.45, Form::Glow, 0., y, [-12., -4., -70., -62.]));
            }
            _ => {}
        }
        // The old lamps on desks.
        if let Some(p) = unit.bulb() {
            let power = if unit.what == gear::Gear::Listening { 0.42 } else { 0.75 };
            l.lamps.push(lamp(c, p, 0xffb870, 3., power, Form::Glow, 0., y, [9., 17.6, -58., -49.4]));
        }
    }
    // The long corridor and the galleries.
    gear::wear_out(l, 2, (0., -59.9), 0., 0.);
    gear::wear_out(l, 2, (13.5, -61.95), 0.6, 29.);
    gear::wear_out(l, 2, (-13.5, -59.9), 0.75, 0.);
    gear::wear_out(l, 2, (-7.5, -55.), 0.55, 0.);
    gear::wear_out(l, 2, (7.5, -55.), 0.5, 31.);
    // The corridor in front of the cells.
    let hall = [-12., -9., -58., -46.];
    l.lamps.push(lamp(c, V(-10.5, high, -49.4), 0xdcefe9, 7., 0.62, Form::Tube, 0., y, hall));
    l.lamps.push(lamp(c, V(-10.5, high, -55.4), 0xdcefe9, 7., 0.42, Form::Tube, 29., y, hall));
    l.lamps.push(lamp(c, V(-10.0, y + 1.15, -54.6), 0x9fd0c4, 2.2, 0.35, Form::Glow, 0., y, hall));
    // One lamp above the table. Its light goes through the mirror, onto whoever sits behind it.
    l.lamps.push(lamp(c, V(12.9, y + 2.42, -47.75), 0xffdfb0, 7., 1.25, Form::Shade, 0., y, [9., 18., -49.4, -46.]));
    let dark = [9., 17.6, -58., -49.4];
    l.lamps.push(lamp(c, V(12.9, y + 1.5, -49.95), 0xffdfb0, 4., 0.22, Form::Glow, 0., y, dark));
    l.lamps.push(lamp(c, V(14.0, y + 1.2, -50.5), 0x86c0e8, 2.4, 0.36, Form::Glow, 0., y, dark));
    l.lamps.push(lamp(c, V(11.2, y + 1.1, -50.5), 0x9fd0c4, 2.2, 0.28, Form::Glow, 0., y, dark));
    l.lamps.push(lamp(c, V(11.4, high, -56.0), 0xcfe4e0, 6.5, 0.40, Form::Tube, 0., y, dark));
    l.dead.push(lamp(c, V(15.6, high, -54.4), 0xcfe4e0, 6., 1., Form::Tube, 0., y, dark));
}
pub fn furnish(l: &mut Level) {
    put(l, FLOOR[2], &[
        // --- The extraction theatre ---
        // The long worktop in the west.
        (Gallon, -15.95, -45.62, 12.), (Meter, -15.35, -45.52, -20.), (Soap, -14.42, -45.74, S),
        (Microscope, -12.3, -45.5, 14.), (Labstool, -12.35, -44.75, 160.), (Clipboard, -12.85, -45.42, 24.), (Medkit, -11.1, -45.62, -8.),
        (Circuit, -11.7, -45.55, 30.), (Thermos, -13.25, -45.42, 0.), (Pedalbin, -16.62, -45.55, S),
        // The one in the east.
        (Burner, 9.62, -45.55, 0.), (Canister, 11.45, -45.62, 10.), (Soap, 10.5, -45.75, S), (Gallon, 9.4, -45.7, -14.),
        // Below the window: what they need all the time, and a radio against the quiet.
        (Radio, -2.2, -45.62, 14.), (Medkit, -3.1, -45.6, 6.), (Binder, -3.9, -45.6, 80.), (Papers, -4.5, -45.52, 4.),
        (Carton, 4.9, -45.62, 3.), (Photocamera, 2.3, -45.6, 40.), (Clipboard, 3.1, -45.6, -14.), (Thermos, 3.8, -45.7, 0.),
        (Extinguisher, -5.72, -45.7, S),
        // Around the chairs.
        (Steelcart, -7.55, -38.72, N), (Medkit, -7.7, -38.72, 170.), (Meter, -7.44, -38.72, 190.),
        (Rollstool, -13.25, -38.5, 30.), (Rollstool, -10.35, -38.9, 80.), (Rollstool, -5.75, -38.9, 10.),
        (Openbin, -15.05, -37.3, 80.), (Openbin, -4.0, -35.9, 170.), (Steelcart, -15.05, -38.3, E), (Clipboard, -15.05, -38.5, 100.),
        (Wheelchair, -16.6, -35.3, 60.), (Wheelchair, 2.9, -35.5, 215.), (Tubcart, 8.9, -34.85, N),
        // The console.
        (Rollstool, 5.9, -39.3, 20.), (Thermos, 5.55, -38.25, 0.), (Openbin, 5.4, -37.5, 10.),
        // Wet work.
        (Microscope, 13.85, -39.9, W), (Microscope, 14.75, -38.6, E), (Burner, 14.8, -40.3, 0.),
        (Clipboard, 13.8, -39.35, -70.), (Papers, 14.85, -37.6, 80.), (Meter, 13.85, -37.4, -80.), (Medkit, 14.8, -41.1, 95.),
        (Highstool, 13.0, -39.9, 100.), (Labstool, 15.6, -38.7, -70.), (Highstool, 15.75, -40.2, -110.), (Labstool, 13.1, -38.2, 60.),
        (Bluedrum, 17.5, -35.0, 20.), (Pedalbin, 17.6, -38.3, W), (Wheelchair, 16.6, -34.9, -30.), (Pedalbin, -9.6, -34.4, N),
        // Where they sign.
        (Plainchair, 13.0, -46.92, 176.), (Foldchair, 11.62, -47.55, 82.), (Openbin, 9.45, -46.55, E), (Clock, 15.0, -46.3, N),
        (Eye, 17.5, -46.4, N), (Carton, 14.9, -46.5, 4.),
        // Behind the mirror.
        (Taskchair, 13.5, -51.25, 14.), (Steelcart, 9.95, -49.95, N), (Medkit, 9.8, -49.95, 175.), (Drawers, 11.2, -57.4, S), (Drawers, 12.4, -57.4, S),
        (Cabinet, 14.9, -57.45, S), (Portrait, 13.6, -57.5, S), (Carton, 9.6, -57.4, 4.), (Carton, 9.6, -57.4, -8.), (Binder, 14.15, -52.8, 60.),
        (Cabinet, 17.3, -53.6, W), (Openbin, 14.9, -50.0, S), (Papers, 12.95, -53.35, 80.),
        // The cells, and the way to them.
        (Tub, -17.4, -54.7, 86.), (Tub, -13.1, -49.6, 0.), (Labstool, -9.95, -54.2, -80.), (Eye, -11.4, -46.4, N), (Pedalbin, -9.45, -49.9, W),
        (Steelcart, -9.45, -48.4, W), (Canister, -9.45, -48.6, 80.), (Extinguisher, -9.35, -53.3, W),
        // The corridor: a leak that nobody looks for any more.
        (Tub, -12.9, -58.75, 14.), (Wetfloor, -11.7, -59.5, 24.), (Wheelchair, -8.3, -57.0, 96.), (Openbin, 8.62, -53.3, W),
        // Where the lift stops.
        (Wheelchair, 17.2, -62.75, -68.), (Extinguisher, 14.45, -65.7, S), (Clock, 14.75, -58.13, N), (Openbin, 14.45, -58.35, N),
        // Project NULL.
        (Wheelchair, -9.9, -62.9, 24.), (Rollstool, -8.9, -64.55, 40.),
        // Records of those who agreed.
        (Shelves, 1.0, -69.5, S), (Shelves, 2.3, -69.5, S), (Carton, 5.4, -69.4, 0.), (Carton, 5.4, -68.8, 6.),
        (Carton, 5.4, -69.1, -4.), (Chest, -3.5, -64.6, 90.), (Papers, -3.5, -64.6, 85.),
        // They came in chairs. The chairs stayed.
        (Wheelchair, 7.0, -69.2, 4.), (Wheelchair, 8.1, -69.2, -5.), (Wheelchair, 9.2, -69.1, 8.), (Wheelchair, 10.4, -69.1, -14.),
        (Wheelchair, 7.1, -67.7, 12.), (Carton, 13.4, -63.9, 0.), (Carton, 13.4, -64.5, 5.), (Carton, 13.4, -64.2, -7.),
        (Tub, 13.4, -65.6, 0.), (Shelves, 13.4, -67.2, W),
    ]);
}
