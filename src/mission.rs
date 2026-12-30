//! Mission 01, "A Debt of Memory": objectives, documents and the ending.
//!
//! There are two ways to deal with Voss. The short one is to kill him. The long
//! one is to collect three pieces of evidence, broadcast them from the archive
//! core, put him to sleep and sever the neural link that keeps him in power.
use super::*;

/// Messages for the three intel files on the approach. Their effects are in
/// `Game::take`: Voss is located, street cameras go dark, his armour fails.
pub const INTEL: [&str; 3] = [
    "SCHEDULE   /   VOSS WALKS THE UPPER FLOORS TONIGHT",
    "KEY FOUND   /   STREET CAMERAS OFFLINE",
    "DOSSIER   /   VOSS ARMOR DISABLED",
];
pub const EVIDENCE: [&str; 3] = ["BILLING LEDGER", "CONSENT DOSSIER", "ENCRYPTION KEY"];
pub const NOTE_VOSS_ROUTINE: usize = 7;
/// The file about the player.
pub const NOTE_NULL: usize = 5;
/// The letter in the player's old flat.
pub const NOTE_HOME: usize = 15;
/// Two from Market Row (eastside.rs): the cook's flat, and the pawnbroker's ledger.
pub const NOTE_COOK: usize = 20;
pub const NOTE_PAWN: usize = 21;
/// The two notes in the pump works, see westside.rs.
pub const NOTE_LOG: usize = 22;
pub const NOTE_ROOM: usize = 23;

/// Documents: a title and the lines below it. The index is `Loot::id`.
pub const NOTES: [(&str, &[&str]); 24] = [
    (
        "CARRIAGE 4 / SCRATCHED INTO A SEAT",
        &[
            "They shut the line the week after the clinic opened.",
            "My sister went in for a cheap eye. She came back",
            "with the eye and without our mother's face.",
            "",
            "The service door north of the platform still opens.",
            "It goes all the way under the tower.",
        ],
    ),
    (
        "GENERATOR HALL / SHIFT NOTICE",
        &[
            "Do not shut down both sets. Ever.",
            "The building has no backup since the last audit.",
            "Without mains: no lights, no cameras, no lifts,",
            "and every magnetic lock lets go.",
            "",
            "Sump pump is out. Keep live cable away from water.",
        ],
    ),
    (
        "LOCKER 12 / HANDWRITTEN",
        &[
            "Card reader rules, again, for the new ones:",
            "Spare staff card stays in the security office.",
            "The grille behind the office is loose. Fix it",
            "before somebody small and curious finds out.",
        ],
    ),
    (
        "INTERNAL MEMO / CLIENT RETENTION",
        &[
            "Please stop using the word victim in tickets.",
            "The approved term is memory donor.",
            "",
            "Billing questions go to records, west wing.",
            "The ledger does not leave that room.",
        ],
    ),
    (
        "MEETING ROOM 1 / WHITEBOARD EXPORT",
        &[
            "Transfer window: before sunrise",
            "4 112 backups. Offshore buyer confirmed.",
            "",
            "Open point: archive core can address every screen",
            "in the district. Who signed off on that?",
        ],
    ),
    (
        "PROJECT NULL / LAST ENTRY",
        &[
            "Subject 0 reached the far side of the room before",
            "the door opened. Not fast. Simply elsewhere.",
            "",
            "Director Voss ordered the wing burned and the",
            "records emptied. He kept the couch.",
            "",
            "If you are reading this, you were never here.",
            "Happy birthday.",
        ],
    ),
    (
        "NETWORK OPERATIONS / TICKET 7741",
        &[
            "The core accepts a broadcast only with all three:",
            "the ledger from records, the consent dossier from",
            "the clean lab and the director's private key.",
            "",
            "He keeps the key in his study. Of course he does.",
        ],
    ),
    (
        "BOARDROOM / DIRECTOR'S EVENING",
        &[
            "Study. Glass floor, to think. Boardroom.",
            "Archive core. Extraction theatre. Garden.",
            "Then again, until the transfer completes.",
            "",
            "If the alarm sounds he goes to the safe room",
            "behind the living room. Nobody else has the code.",
        ],
    ),
    (
        "STUDY / UNSENT",
        &[
            "I remember every birthday they sold me.",
            "None of them are mine. I stopped minding",
            "around the time I stopped ageing.",
            "",
            "The cradle is all that holds me together.",
            "Cut the link and I am one old man again.",
        ],
    ),
    (
        "NIGHT MARKET / FLYER",
        &[
            "We buy memories! Childhoods paid double!",
            "",
            "On the back, in pencil:",
            "Scaffolding on the east face. No cameras.",
            "All the way to the roof if your arms hold.",
        ],
    ),
    (
        "KENNEL 04 / HANDLER'S CARD",
        &[
            "Retriever. Wakes when the tower is on full alert.",
            "He follows footsteps, not faces. Darkness is no help.",
            "Loses them in water, in rain, and over long jumps.",
            "Hates EMP. Hates whistles. Do not whistle.",
            "",
            "The file says he volunteered. The file says a lot.",
            "He still looks up when somebody says Tomas.",
        ],
    ),
    (
        "PROTECTION CONTRACT / ANNEX C",
        &[
            "The Protector does not speak, drink or take leave.",
            "He is never more than a few steps from the client.",
            "",
            "His field stops one blow from the front, then needs",
            "a moment. Current and EMP go straight through it.",
            "After each jump the coils run cold. Do not mention",
            "to the client where the coils came from.",
        ],
    ),
    (
        "LETHE HOUSE / TERMS OF TENANCY",
        &[
            "Rent is due on the first. We accept credits, or",
            "one (1) afternoon of good quality. Weddings count",
            "as three. Grief is not accepted at this counter.",
            "",
            "All balances are kept on this terminal. There is",
            "no copy. Please stop asking the clerk about it.",
        ],
    ),
    (
        "FLAT 1-04 / NOTE TO SELF, NO. 212",
        &[
            "Your name is Mara. The cat is real. The door to",
            "the left is the bathroom, the one straight ahead",
            "is NOT.",
            "",
            "You had a daughter. Do not sell that one.",
            "If they say you already did: they are lying.",
        ],
    ),
    (
        "FLAT 1-02 / CLEANER'S ROTA",
        &[
            "Tower, night shift. Floors 1 to 4. My card works",
            "on every staff door, and nobody has ever once",
            "looked at my face while I used it.",
            "",
            "Take the hoist behind the market home. The crane",
            "ends right above their roof. Nobody checks up there.",
        ],
    ),
    (
        "FLAT 3-03 / PINNED TO THE BLANKET",
        &[
            "They will tell you there was never anyone here.",
            "So I kept the rent paid, and I kept it dusty.",
            "You liked chess, and the window, and being called",
            "by your name. I can't write it down. They took",
            "that from me too.",
            "",
            "It is your move.   W.",
        ],
    ),
    (
        "COLLECTIONS / FLAT 2-08",
        &[
            "Tenant six weeks behind. Settled in kind: school,",
            "first snow, a dog. Tenant no longer recognised",
            "the flat and left it voluntarily.",
            "",
            "Flat 3-03 is paid up, but no one has seen the",
            "tenant. Door sealed. There is a hatch in the roof.",
        ],
    ),
    (
        "FLAT 3-05 / ON THE BACK OF A PERMIT",
        &[
            "They stopped the job the day the arm reached the",
            "tower. Funny, that. It still ends a step away from",
            "their roof, and they never sent anyone to fold it.",
            "",
            "I go up to feed the birds. From out there you can",
            "see him walk around in his glass box at night.",
        ],
    ),
    (
        "FACILITIES / FIRE DRILL, LESSONS LEARNED",
        &[
            "1. Staff doors on the storey open by themselves",
            "when the bell rings. That is the law, not a bug.",
            "2. Leave your desk. Do not wait for your backup.",
            "3. Wet floors and floor sockets. Need we go on.",
            "4. The Director is taken to his safe room for as",
            "long as it rings. Please stop storing fuel there.",
        ],
    ),
    (
        "STORAGE / UNCLAIMED",
        &[
            "After ninety days a memory nobody has called for",
            "belongs to the house. After a year the glass is",
            "rinsed and used again.",
            "",
            "Please do not hold them up to the light any more.",
            "Two of you have resigned over a birthday party.",
        ],
    ),
    (
        "LONG NIGHT / ABOVE THE COOK'S BED",
        &[
            "To whoever comes in by the window: the till",
            "downstairs is empty, it is only there to be found.",
            "If you must take something, take soup.",
            "",
            "And if you see a grey cat, she answers to nothing.",
            "She used to come when I called. One of us sold",
            "her name, and I am fairly sure it was me.",
        ],
    ),
    (
        "PAWNBROKER / LEDGER, THIS WEEK",
        &[
            "Clock, runs backwards ............ 30",
            "First kiss, slightly worn ........ 45",
            "Wedding, hers .................... 60",
            "Wedding, his ................. no bid",
            "",
            "Man from the tower on Friday, as always. Buys",
            "faces, any faces. He never asks whose they are.",
        ],
    ),
    // The pump works in the west, see westside.rs.
    (
        "CONTROL ROOM / SHIFT LOG",
        &[
            "Load from the tower up nine percent. Something",
            "new is running up there, and it runs hot.",
            "02:10  Fan six stopped. Started it by hand.",
            "02:40  Water came back warm and smelled of",
            "flowers. Not going into the report.",
            "03:05  Steps on the big pipe under the roof.",
            "Nobody ever looks up there. I did not either.",
        ],
    ),
    (
        "ROOM 14 / BESIDE A PHOTOGRAPH",
        &[
            "We pay your rent now, all of us, in turns.",
            "You would say we should not have.",
            "",
            "The tower says you sold them eleven years and",
            "left by the front door. Nobody saw you leave.",
            "",
            "Your boots are where you put them.",
        ],
    ),
];

/// One line in the objectives overlay.
pub struct Goal {
    pub text: String,
    pub done: bool,
    pub optional: bool,
}

impl Game {
    /// Current objectives, worked out from the state of the world.
    pub fn goals(&self) -> Vec<Goal> {
        let cells = self
            .guards
            .iter()
            .filter(|g| g.role == Role::Subject)
            .count();
        let proof = self.evidence.iter().filter(|e| **e).count();
        let goal = |text: &str, done, optional| Goal {
            text: text.into(),
            done,
            optional,
        };
        vec![
            goal("LOCATE DIRECTOR VOSS", self.located || self.fate != Fate::Active, false),
            goal("NEUTRALIZE VOSS", self.fate != Fate::Active, false),
            goal("EXTRACT FROM THE EAST PAD", self.won, false),
            goal(&format!("COLLECT EVIDENCE  {proof} / 3"), proof == 3, true),
            goal("BROADCAST FROM THE ARCHIVE CORE", self.exposed, true),
            goal(
                &format!("FREE THE SUBJECTS  {} / {cells}", self.tally.rescued),
                self.tally.rescued as usize == cells,
                true,
            ),
            goal(
                "DISABLE SURVEILLANCE",
                self.cams.iter().all(|c| c.dead || c.off > 1000.),
                true,
            ),
            goal(
                "FIND THE ROOM THAT IS NOT ON THE PLANS",
                self.notes.contains(&NOTE_NULL),
                true,
            ),
            goal("WIPE THE RENT LEDGER OF LETHE HOUSE", self.forgiven, true),
            goal("FIND YOUR OLD FRONT DOOR", self.notes.contains(&NOTE_HOME), true),
        ]
    }
    /// Where the HUD marker points, if anywhere.
    pub fn waypoint(&self) -> Option<(V, &'static str)> {
        if self.fate != Fate::Active {
            Some((EXIT, "EXTRACT"))
        } else if self.located {
            Some((self.guards[0].b.p, "VOSS"))
        } else if self.b.p.2 < -34. || self.b.p.1 < -1. {
            // Inside, or below: finding him is up to the player now.
            None
        } else {
            Some((V(0., 0.3, -34.), "VOSS NEURAL SYSTEMS"))
        }
    }
    /// Send the evidence to every screen in the district.
    pub fn broadcast(&mut self) {
        if self.exposed {
            return;
        }
        let missing: Vec<_> = (0..3).filter(|&i| !self.evidence[i]).collect();
        if let Some(&i) = missing.first() {
            self.say(&format!("REJECTED   /   MISSING {}", EVIDENCE[i]));
            self.sounds.push(Cue::Denied);
            return;
        }
        self.exposed = true;
        self.located = true;
        self.sounds.push(Cue::Objective);
        self.say("DISTRICT KNOWS   /   SEDATE VOSS AND SEVER HIS LINK");
        // His bodyguards are paid by a company that no longer exists.
        for g in &mut self.guards {
            if matches!(g.role, Role::Warden | Role::Protector) {
                g.mind = Mind::Cower;
                g.since = 0.;
                g.alert = 0.;
            }
        }
    }
    /// Delete what everybody in Lethe House owes.
    pub fn forgive(&mut self) {
        if self.forgiven {
            return;
        }
        self.forgiven = true;
        self.sounds.push(Cue::Objective);
        self.say("LEDGER WIPED   /   LETHE HOUSE HAS NOT SEEN YOU");
        // Nobody there is afraid of the player any more.
        for g in &mut self.guards {
            if !g.hostile() && !g.boss && level::homes::inside(g.b.p) && g.up() && g.mind != Mind::Routine {
                g.mind = Mind::Routine;
                g.since = 0.;
                g.alert = 0.;
            }
        }
    }
    /// What the closing screen wants to know and nobody else keeps (debrief.rs).
    pub fn take_note(&mut self) {
        self.tally.tested |= self.cheats.at_work();
        if self.tally.entry.is_some() || !self.beat.is_multiple_of(30) {
            return;
        }
        // The rooms of the tower lie between these walls. The street and its roofs are open.
        let p = self.b.p;
        if p.0.abs() < 19. && (-71. ..-34.).contains(&p.2) {
            let chest = p + Y;
            self.tally.entry = level().zones.iter().position(|z| z.holds(chest)).filter(|&i| level().zones[i].open < 0.5);
        }
    }
    /// Title for the closing screen, from how the mission was played.
    pub fn verdict(&self) -> &'static str {
        let t = &self.tally;
        let quiet = t.spotted == 0;
        match () {
            _ if quiet && t.kills == 0 && self.fate == Fate::Severed => "NULL REFERENCE",
            _ if quiet && t.kills <= 1 => "GHOST",
            _ if t.kills == 0 => "CLEAN HANDS",
            _ if quiet => "UNSEEN BLADE",
            _ if t.civilians > 2 => "MONSTER",
            _ if t.kills > 25 => "MASSACRE",
            _ if t.kills > 10 => "PREDATOR",
            _ => "OPERATIVE",
        }
    }
}
