//! The third floor: archive, network room and the core: what stands where.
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
    light(l);
}

/// Cold tubes where the servers breathe in, hardly anything where they breathe out, and two
/// warm lamps on tables.
fn light(l: &mut Level) {
    let y = FLOOR[3];
    let c = Circuit::Archive;
    let hall = [-18., 18., -46., -34.];
    let high = y + 4.6 - HANG;
    for (x, z, power, flicker) in [(-13.25, -42.4, 0.85, 0.), (-13.25, -36.9, 0.55, 23.), (13.25, -42.4, 0.60, 0.), (13.25, -36.9, 0.85, 0.), (-1.6, -44.0, 0.40, 0.)] {
        l.lamps.push(lamp(c, V(x, high, z), 0x9fd4e2, 7.5, power, Form::Tube, flicker, y, hall));
    }
    for (x, z) in [(4.6, -43.), (-4.6, -37.), (9.75, -42.4)] {
        l.dead.push(lamp(c, V(x, high, z), 0x9fd4e2, 8., 1., Form::Tube, 0., y, hall));
    }
    // A work light somebody left between the backs, to find the right plug.
    l.lamps.push(lamp(c, V(9.75, y + 1.9, -37.9), 0xffb070, 4.2, 0.55, Form::Glow, 0., y, hall));
    l.lamps.push(lamp(c, V(-9.75, y + 1.9, -41.0), 0xff7040, 3.6, 0.30, Form::Glow, 0., y, hall));
    // The memories shine through their glass.
    for x in [-7.0, 7.0] {
        for z in [-42.2, -36.8] {
            l.lamps.push(lamp(c, V(x, y + 1.7, z), 0x6fb8c8, 3.4, 0.40, Form::Glow, 0., y, hall));
        }
    }
    // The lamps on tables. Their boxes end before the windows, or each of them would hang in the
    // panes as a white ball.
    for unit in gear::UNITS.iter().filter(|u| u.at.1 == y) {
        if let Some(p) = unit.bulb() {
            let room = if p.0 < -9. && p.2 < -46. { [-17.6, -9., -58., -46.] } else { [-18., 18., -46., -34.4] };
            l.lamps.push(lamp(c, p, 0xffb870, 3.3, if unit.what == gear::Gear::Index(13) { 0.95 } else { 1.1 }, Form::Glow, 0., y, room));
        }
    }
    // Down in the open floor.
    l.lamps.push(lamp(c, V(-13.40, y + 0.34, -43.78), 0xffd9a8, 2.6, 0.5, Form::Glow, 0., y, hall));
    // Network control: screens, and one tube.
    let net = [-18., -9., -58., -46.];
    l.lamps.push(lamp(c, V(-13.2, high, -47.6), 0xa8dbe6, 7., 0.75, Form::Tube, 0., y, net));
    l.lamps.push(lamp(c, V(-12.6, high, -55.6), 0xa8dbe6, 6., 0.40, Form::Tube, 31., y, net));
    for (z, power) in [(-51.0, 0.5), (-53.0, 0.4)] {
        l.lamps.push(lamp(c, V(-15.95, y + 1.55, z), 0x7fc4e4, 2.8, power, Form::Glow, 0., y, [-17.6, -9., -58., -46.]));
    }
    // Between the shelves of the unclaimed.
    for unit in gear::UNITS.iter().filter(|u| matches!(u.what, gear::Gear::Jars(_))) {
        l.lamps.push(lamp(c, unit.at(0., 0.95, 0.75), 0x69a9b8, 3.6, 0.34, Form::Glow, 0., y, [-4., 6., -69.6, -62.]));
    }
    // The core lights its own room.
    let core = [9., 18., -58., -46.];
    for (x, z) in [(14.0, -52.), (17.3, -52.), (15.6, -50.4), (15.6, -53.6)] {
        l.lamps.push(lamp(c, V(x, y + 2.9, z), 0xb4dce4, 5., 0.62, Form::Glow, 0., y, [9.4, 17.6, -58., -46.]));
    }
    l.lamps.push(lamp(c, V(11.2, high, -56.2), 0xa8dbe6, 6., 0.40, Form::Tube, 0., y, core));
    // Enough to see the wall one walks along.
    l.lamps.push(lamp(c, V(11.0, high, -49.6), 0xa8dbe6, 6.5, 0.46, Form::Tube, 0., y, core));
}

pub fn furnish(l: &mut Level) {
    put(l, FLOOR[3], &[
        // The index and the workbench by the window.
        (Highstool, 0.5, -39.0, 190.), (Highstool, 5.0, -35.5, 10.), (Toolbox, 6.15, -34.5, 172.), (Meter, 4.15, -34.35, 200.),
        (Openbin, 6.75, -34.8, 0.), (Carton, 7.6, -34.6, 6.), (Carton, 7.6, -34.6, -8.),
        (Steelcart, -5.9, -39.4, 80.), (Stepladder, -10.35, -42.4, 80.), (Tub, -16.6, -35.2, 0.),
        (Flatcart, 6.6, -39.6, 12.), (Crate, 16.2, -34.9, 5.), (Crate, 16.2, -34.9, -6.), (Boombox, 16.2, -34.85, 172.), (Handtruck, 16.6, -44.7, S),
        (Utility, 17.0, -45.4, S), (Powerbox, 13.6, -45.4, S), (Powerbox, 12.8, -45.4, S), (Circuit, 9.8, -34.8, 20.), (Toolbox, 10.2, -37.7, 60.),
        (Cordage, -9.9, -34.5, S), (Bigfan, 9.4, -38.9, 170.),
        // Network control.
        (Taskchair, -15.2, -50.9, W), (Foldchair, -11.6, -50.6, E), (Thermos, -16.2, -53.7, 0.), (Openbin, -14.6, -54.6, 20.),
        (Cordage, -16.9, -57.5, S), (Kettle, -16.6, -49.8, 60.), (Extinguisher, -9.4, -47.0, W), (Clock, -10.2, -46.6, N),
        // The core.
        (Bluedrum, 9.7, -57.3, 0.), (Bluedrum, 10.35, -57.4, 50.), (Utility, 17.4, -47.4, W), (Utility, 17.4, -48.1, W), (Extinguisher, 9.6, -46.6, N),
        (Toolcart, 12.6, -46.6, N), (Thermos, 12.55, -52.75, 0.),
        // Where the lift stops: old machines, and a fan against the water below a pipe.
        (Flatcart, 17.15, -63.2, S), (Bigfan, 14.7, -65.3, 38.), (Wetfloor, 15.3, -62.6, 20.), (Tub, 16.05, -64.2, 12.), (Extinguisher, 17.35, -65.7, S),
        (Carton, 14.5, -58.45, 4.), (Carton, 14.5, -58.45, -9.), (Crate, 15.15, -58.4, 3.),
        // Cooling.
        (Toolcart, -4.7, -65.0, W), (Toolbox, -4.7, -65.2, -95.), (Toolchest, -4.7, -68.6, W), (Jerrycan, -11.5, -69.0, 90.), (Jerrycan, -11.5, -68.6, 84.),
        (Tub, -11.5, -66.0, 4.), (Wetfloor, -8.6, -66.6, 40.), (Tub, 13.4, -69.3, 3.), (Propane, 6.5, -69.4, 0.),
        (Propane, 6.5, -69.0, 40.), (Cabinet, 13.4, -65.2, W), (Handtruck, 6.6, -66.6, E),
        // Spare parts.
        (Shelves, -3.3, -69.5, S), (Shelves, -2.0, -69.5, S), (Rack, -0.7, -69.4, S), (Rack, 0.4, -69.4, S),
        (Chest, 4.6, -69.4, 0.), (Chest, 4.6, -69.4, 4.), (Circuit, 4.4, -69.4, 30.), (Carton, -3.5, -64.4, 90.),
        (Carton, -3.5, -63.8, 84.), (Carton, -3.5, -64.1, 97.), (Laptop, 2.78, -69.4, 8.), (Cabinet, 2.6, -69.4, S),
    ]);
}
