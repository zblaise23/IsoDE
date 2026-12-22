//! Dialogue trees as static data. Nodes can set story flags on entry;
//! options can be hidden by flags and can gate on a GURPS skill roll.

use crate::rules::Skill;

#[derive(Clone, Copy)]
pub enum Act {
    Goto(usize),
    End,
    Check { skill: Skill, modifier: i32, pass: usize, fail: usize },
}

pub struct Opt {
    pub text: &'static str,
    pub act: Act,
    pub hide_if: Option<&'static str>,
}

pub struct Node {
    pub speaker: &'static str,
    pub text: &'static str,
    pub sets: &'static [&'static str],
    pub options: &'static [Opt],
}

const fn opt(text: &'static str, act: Act) -> Opt {
    Opt { text, act, hide_if: None }
}

pub static VASQUEZ: &[Node] = &[
    // 0
    Node {
        speaker: "VASQUEZ",
        text: "Keep your voice down. You're Marlow's guy? ...Fine. Halcyon bought the old Kessler cannery three months ago. \
               Nobody cans anything in there. Trucks come in full at night and leave lighter, and the cops don't come down this street anymore.",
        sets: &[],
        options: &[
            opt("What's inside?", Act::Goto(1)),
            Opt {
                text: "Marlow said you'd have a way in. Don't make me tell him you held out on me.",
                act: Act::Check { skill: Skill::FastTalk, modifier: -1, pass: 2, fail: 3 },
                hide_if: Some("pressed_vasquez"),
            },
            opt("Who is Halcyon, really?", Act::Goto(4)),
            opt("I'll take it from here.", Act::End),
        ],
    },
    // 1
    Node {
        speaker: "VASQUEZ",
        text: "Private security. Not rent-a-cops. They stand like ex-military and they don't talk to each other. \
               There's an office in the back with a terminal. Whatever Halcyon's moving, the paperwork's on that machine.",
        sets: &[],
        options: &[opt("Something else.", Act::Goto(0)), opt("Got it.", Act::End)],
    },
    // 2
    Node {
        speaker: "VASQUEZ",
        text: "...Christ. Okay. 'LANTERN-7'. A driver gave it up after his fourth whiskey. \
               Nobody's seen him since, so do me a favour and forget my face.",
        sets: &["pressed_vasquez", "code"],
        options: &[opt("Something else.", Act::Goto(0)), opt("Thanks.", Act::End)],
    },
    // 3
    Node {
        speaker: "VASQUEZ",
        text: "Marlow doesn't own me, friend. You want in, find your own way in.",
        sets: &["pressed_vasquez"],
        options: &[opt("Something else.", Act::Goto(0)), opt("Suit yourself.", Act::End)],
    },
    // 4
    Node {
        speaker: "VASQUEZ",
        text: "On paper? Water treatment, logistics, defense subcontracting. Try to find out who owns Halcyon and you get a holding \
               company in Luxembourg, owned by a trust in the Caymans, owned by nobody. Nobody who can afford forty armed guards.",
        sets: &[],
        options: &[opt("Something else.", Act::Goto(0)), opt("Comforting.", Act::End)],
    },
];

pub const LANTERN_TITLE: &str = "HALCYON // SITE 9 // TERMINAL 02";

pub const LANTERN_TEXT: &[&str] = &[
    "> MAIL  /INTERNAL  /EYES-ONLY",
    "",
    "FROM:  R. Thorne, Directorate of Special Projects",
    "TO:    Site 9 Logistics",
    "RE:    LANTERN, Phase II",
    "",
    "Shipments 40 through 46 cleared Port Authority under",
    "municipal water-treatment manifests. Introduction into",
    "the Eastside reservoirs begins on the 14th.",
    "",
    "Reminder: the Mayor's office believes this is a",
    "fluoridation contract. It will stay that way.",
    "",
    "The Committee expects behavioural compliance metrics",
    "from the Eastside sample population by Q3.",
    "",
    "                                          -- R.T.",
];
