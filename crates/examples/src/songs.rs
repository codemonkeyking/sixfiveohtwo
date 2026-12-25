//! The songs of carols and xmas as they are written, for the tests to compare
//! with what is heard.

/// A melody as note:sixteenths, and how many ticks a sixteenth takes.
pub struct Carol {
    pub title: &'static str,
    pub tempo: u32,
    pub melody: &'static str,
}

pub const CAROLS: [Carol; 20] = [
    Carol {
        title: "Jingle Bells",
        tempo: 5,
        melody: "
            B4:4 B4:4 B4:8  B4:4 B4:4 B4:8  B4:4 D5:4 G4:6 A4:2  B4:16
            C5:4 C5:4 C5:6 C5:2  C5:4 B4:4 B4:4 B4:2 B4:2  B4:4 A4:4 A4:4 B4:4  A4:8 D5:8
            B4:4 B4:4 B4:8  B4:4 B4:4 B4:8  B4:4 D5:4 G4:6 A4:2  B4:16
            C5:4 C5:4 C5:6 C5:2  C5:4 B4:4 B4:4 B4:2 B4:2  D5:4 D5:4 C5:4 A4:4  G4:16
        ",
    },
    Carol {
        title: "O Tannenbaum",
        tempo: 8,
        melody: "
            C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2
            C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2
            C5:2 C5:3 A4:1 D5:6 C5:2  C5:3 A#4:1 A#4:6 A#4:2  A#4:3 G4:1 C5:6 A#4:2  A#4:3 A4:1 A4:4 R:2
            C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2
        ",
    },
    Carol {
        title: "Deck the Halls",
        tempo: 5,
        melody: "
            C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  G4:2 A4:2 A#4:2 G4:2 A4:6 G4:2  F4:4 E4:4 F4:8
            C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  G4:2 A4:2 A#4:2 G4:2 A4:6 G4:2  F4:4 E4:4 F4:8
            G4:6 A4:2 A#4:4 G4:4  A4:6 A#4:2 C5:4 G4:4  A4:2 B4:2 C5:4 D5:2 E5:2 F5:4  E5:4 D5:4 C5:8
            C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  D5:2 D5:2 D5:2 D5:2 C5:6 A#4:2  A4:4 G4:4 F4:8
        ",
    },
    Carol {
        title: "We Wish You a Merry Christmas",
        tempo: 5,
        melody: "
            D4:4 G4:4 G4:2 A4:2 G4:2 F#4:2  E4:4 E4:4 E4:4  A4:4 A4:2 B4:2 A4:2 G4:2  F#4:4 D4:4 D4:4
            B4:4 B4:2 C5:2 B4:2 A4:2  G4:4 E4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8
            D4:4 G4:4 G4:4 G4:4  F#4:8 F#4:4  G4:4 F#4:4 E4:4  D4:8 A4:4
            B4:4 A4:4 G4:4  D5:4 D4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8
            D4:4 G4:4 G4:2 A4:2 G4:2 F#4:2  E4:4 E4:4 E4:4  A4:4 A4:2 B4:2 A4:2 G4:2  F#4:4 D4:4 D4:4
            B4:4 B4:2 C5:2 B4:2 A4:2  G4:4 E4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8
        ",
    },
    Carol {
        title: "Silent Night",
        tempo: 7,
        melody: "
            G4:6 A4:2 G4:4  E4:12  G4:6 A4:2 G4:4  E4:12
            D5:8 D5:4  B4:12  C5:8 C5:4  G4:12
            A4:8 A4:4  C5:6 B4:2 A4:4  G4:6 A4:2 G4:4  E4:12
            A4:8 A4:4  C5:6 B4:2 A4:4  G4:6 A4:2 G4:4  E4:12
            D5:8 D5:4  F5:6 D5:2 B4:4  C5:12  E5:12
            C5:4 G4:4 E4:4  G4:6 F4:2 D4:4  C4:12
        ",
    },
    Carol {
        title: "O Come, All Ye Faithful",
        tempo: 7,
        melody: "
            G4:4  G4:8 D4:4 G4:4  A4:8 D4:8  B4:4 A4:4 B4:4 C5:4  B4:8 A4:4 G4:4
            G4:8 F#4:4 E4:4  F#4:4 G4:4 A4:4 B4:4  F#4:8 E4:6 D4:2  D4:12 R:4
            D5:8 C5:4 B4:4  C5:8 B4:8  A4:4 B4:4 G4:4 A4:4  F#4:6 E4:2 D4:4 G4:4
            G4:4 F#4:4 G4:4 A4:4  G4:8 D4:4 B4:4  B4:4 A4:4 B4:4 C5:4  B4:8 A4:4 B4:4
            C5:4 B4:4 A4:4 G4:4  F#4:8 G4:4 C5:4  B4:8 A4:6 G4:2  G4:12
        ",
    },
    Carol {
        title: "Joy to the World",
        tempo: 9,
        melody: "
            D5:4 C#5:3 B4:1  A4:6 G4:2  F#4:4 E4:4  D4:6 A4:2  B4:6 B4:2  C#5:6 C#5:2  D5:6 D5:2
            D5:2 C#5:2 B4:2 A4:2  A4:3 G4:1 F#4:2 D5:2  D5:2 C#5:2 B4:2 A4:2  A4:3 G4:1 F#4:2 F#4:2
            F#4:2 F#4:2 F#4:2 F#4:1 G4:1  A4:6 G4:1 F#4:1  E4:2 E4:2 E4:2 E4:1 F#4:1  G4:6 F#4:1 E4:1
            D4:2 D5:4 B4:2  A4:3 G4:1 F#4:2 G4:2  F#4:4 E4:4  D4:8
        ",
    },
    Carol {
        title: "Hark! The Herald Angels Sing",
        tempo: 6,
        melody: "
            D4:4 G4:4 G4:6 F#4:2  G4:4 B4:4 B4:4 A4:4  D5:4 D5:4 D5:6 C5:2  B4:4 A4:4 B4:8
            D4:4 G4:4 G4:6 F#4:2  G4:4 B4:4 B4:4 A4:4  D5:4 A4:4 A4:6 F#4:2  F#4:4 E4:4 D4:8
            D5:4 D5:4 D5:4 G4:4  C5:4 B4:4 B4:4 A4:4  D5:4 D5:4 D5:4 G4:4  C5:4 B4:4 B4:4 A4:4
            E5:4 E5:4 E5:4 D5:4  C5:4 B4:4 C5:8  A4:4 B4:2 C5:2 D5:6 G4:2  G4:4 A4:4 B4:8
            E5:6 E5:2 E5:4 D5:4  C5:4 B4:4 C5:8  A4:4 B4:2 C5:2 D5:6 G4:2  G4:4 A4:4 G4:8
        ",
    },
    Carol {
        title: "The First Noel",
        tempo: 8,
        melody: "
            F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 B4:2 C#5:2  D5:4 C#5:4 B4:4  A4:8 B4:2 C#5:2
            D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:8
            F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 B4:2 C#5:2  D5:4 C#5:4 B4:4  A4:8 B4:2 C#5:2
            D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:8
            F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 D5:2 C#5:2  B4:8 B4:4  A4:12
            D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:12
        ",
    },
    Carol {
        title: "God Rest Ye Merry, Gentlemen",
        tempo: 6,
        melody: "
            E4:4  E4:4 B4:4 B4:4 A4:4  G4:4 F#4:4 E4:4 D4:4  E4:4 F#4:4 G4:4 A4:4  B4:12
            E4:4  E4:4 B4:4 B4:4 A4:4  G4:4 F#4:4 E4:4 D4:4  E4:4 F#4:4 G4:4 A4:4  B4:12
            B4:4  C5:4 A4:4 B4:4 C5:4  D5:4 E5:4 B4:4 A4:4  G4:4 E4:4 F#4:4 G4:4  A4:8
            G4:4 A4:4  B4:8 C5:4 B4:4  B4:4 A4:4 G4:4 F#4:4  E4:8 G4:2 F#4:2 E4:4  A4:8
            G4:4 A4:4  B4:4 C5:4 D5:4 E5:4  B4:4 A4:4 G4:4 F#4:4  E4:12
        ",
    },
    Carol {
        title: "Good King Wenceslas",
        tempo: 6,
        melody: "
            G4:4 G4:4 G4:4 A4:4  G4:4 G4:4 D4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
            G4:4 G4:4 G4:4 A4:4  G4:4 G4:4 D4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
            D5:4 C5:4 B4:4 A4:4  B4:4 A4:4 G4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
            D4:4 D4:4 E4:4 F#4:4  G4:4 G4:4 A4:8  D5:4 C5:4 B4:4 A4:4  G4:8 C5:8  G4:16
        ",
    },
    Carol {
        title: "Angels We Have Heard on High",
        tempo: 6,
        melody: "
            A4:4 A4:4 A4:4 C5:4  C5:6 A#4:2 A4:8  A4:4 G4:4 A4:4 C5:4  A4:6 G4:2 F4:8
            A4:4 A4:4 A4:4 C5:4  C5:6 A#4:2 A4:8  A4:4 G4:4 A4:4 C5:4  A4:6 G4:2 F4:8
            C5:8 D5:2 C5:2 A#4:2 A4:2  A#4:8 C5:2 A#4:2 A4:2 G4:2  A4:8 A#4:2 A4:2 G4:2 F4:2
            G4:6 C4:2 C4:8  F4:4 G4:4 A4:4 A#4:4  A4:8 G4:8
            C5:8 D5:2 C5:2 A#4:2 A4:2  A#4:8 C5:2 A#4:2 A4:2 G4:2  A4:8 A#4:2 A4:2 G4:2 F4:2
            G4:6 C4:2 C4:8  F4:4 G4:4 A4:4 A#4:4  A4:8 G4:8  F4:16
        ",
    },
    Carol {
        title: "Away in a Manger",
        tempo: 8,
        melody: "
            C5:4 C5:6 A#4:2 A4:4 A4:4 G4:4 F4:4 F4:4 E4:4 D4:4 C4:8 C4:4 C4:6 D4:2
            C4:4 C4:4 G4:4 E4:4 D4:4 C4:4 F4:4 A4:8 C5:4 C5:6 A#4:2 A4:4 A4:4 G4:4
            F4:4 F4:4 E4:4 D4:4 C4:8 C4:4 A#4:6 A4:2 G4:4 A4:4 G4:4 F4:4 G4:4 D4:4
            E4:4 F4:8
        ",
    },
    Carol {
        title: "What Child Is This?",
        tempo: 7,
        melody: "
            E4:4 G4:8 A4:4 B4:6 C5:2 B4:4 A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:8 E4:4 E4:6
            D#4:2 E4:4 F#4:8 D#4:4 B3:8 E4:4 G4:8 A4:4 B4:6 C5:2 B4:4 A4:8 F#4:4 D4:6
            E4:2 F#4:4 G4:6 F#4:2 E4:4 D#4:6 C#4:2 D#4:4 E4:12 E4:12 D5:12 D5:6 C#5:2 B4:4
            A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:8 E4:4 E4:6 D#4:2 E4:4 F#4:8 D#4:4 B3:12 D5:12
            D5:6 C#5:2 B4:4 A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:6 F#4:2 E4:4 D#4:6 C#4:2 D#4:4
            E4:8
        ",
    },
    Carol {
        title: "We Three Kings",
        tempo: 7,
        melody: "
            B4:4 A4:2 G4:4 E4:2 F#4:2 G4:2 F#4:2 E4:6 B4:4 A4:2 G4:4 E4:2 F#4:2 G4:2
            F#4:2 E4:6 G4:4 G4:2 A4:4 A4:2 B4:4 B4:2 D5:2 C5:2 B4:2 A4:2 B4:2 A4:2
            G4:4 F#4:2 E4:12 F#4:12 G4:4 G4:2 G4:4 D4:2 G4:4 E4:2 G4:6 G4:4 G4:2 G4:4
            D4:2 G4:4 E4:2 G4:6 G4:4 G4:2 A4:4 B4:2 C5:4 B4:2 A4:4 B4:2 G4:4 G4:2
            G4:4 D4:2 G4:4 E4:2 G4:6
        ",
    },
    Carol {
        title: "The Holly and the Ivy",
        tempo: 7,
        melody: "
            G4:2 G4:2 G4:2 G4:4 E5:4 D5:4 B4:6 G4:2 G4:2 G4:2 G4:4 E5:4 D5:8 D5:2
            C5:2 B4:2 A4:2 G4:4 B4:2 B4:2 E4:4 D4:4 G4:2 A4:2 B4:2 C5:2 B4:4 A4:4
            G4:10 G4:2 G4:2 G4:2 G4:4 E5:4 D5:4 B4:6 G4:2 G4:2 G4:2 G4:4 E5:4 D5:8
            D5:2 C5:2 B4:2 A4:2 G4:4 B4:2 B4:2 E4:4 D4:4 G4:2 A4:2 B4:2 C5:2 B4:4
            A4:4 G4:10
        ",
    },
    Carol {
        title: "Ding Dong Merrily on High",
        tempo: 6,
        melody: "
            G4:4 G4:4 A4:2 G4:2 F#4:2 E4:2 D4:12 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8
            G4:4 G4:4 A4:2 G4:2 F#4:2 E4:2 D4:12 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8
            D5:6 C5:2 B4:2 C5:2 D5:2 B4:2 C5:6 B4:2 A4:2 B4:2 C5:2 A4:2 B4:6 A4:2
            G4:2 A4:2 B4:2 G4:2 A4:6 G4:2 F#4:2 G4:2 A4:2 F#4:2 G4:6 F#4:2 E4:2 F#4:2
            G4:2 E4:2 F#4:6 E4:2 D4:4 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8 D5:6 C5:2
            B4:2 C5:2 D5:2 B4:2 C5:6 B4:2 A4:2 B4:2 C5:2 A4:2 B4:6 A4:2 G4:2 A4:2
            B4:2 G4:2 A4:6 G4:2 F#4:2 G4:2 A4:2 F#4:2 G4:6 F#4:2 E4:2 F#4:2 G4:2 E4:2
            F#4:6 E4:2 D4:4 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8
        ",
    },
    Carol {
        title: "Good Christian Men, Rejoice",
        tempo: 6,
        melody: "
            F4:2 F4:4 F4:2 A4:4 A#4:2 C5:4 D5:2 C5:4 C5:2 F4:4 F4:2 A4:4 A#4:2 C5:4
            D5:2 C5:6 C5:4 D5:2 C5:4 A#4:2 A4:6 F4:4 F4:2 G4:4 G4:2 A4:4 G4:2 F4:4
            G4:2 A4:4 A4:2 C5:4 D5:2 C5:4 A#4:2 A4:6 F4:4 F4:2 G4:4 G4:2 A4:4 G4:2
            F4:4 G4:2 A4:6 D4:4 D4:2 E4:4 E4:2 F4:6 C5:6 A4:4 A4:2 G4:4 G4:2 F4:10
        ",
    },
    Carol {
        title: "Jolly Old Saint Nicholas",
        tempo: 6,
        melody: "
            B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8 E4:2 E4:2
            E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2 B4:2 A4:8 B4:2 B4:2 B4:2 B4:2
            A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8 E4:2 E4:2 E4:2 E4:2 D4:2 D4:2
            G4:4 A4:2 G4:2 A4:2 B4:2 G4:8 B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2
            G4:2 G4:2 G4:2 B4:8 E4:2 E4:2 E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2
            B4:2 A4:8 B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8
            E4:2 E4:2 E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2 B4:2 G4:8
        ",
    },
    Carol {
        title: "O Come, O Come, Emmanuel",
        tempo: 7,
        melody: "
            E4:4 G4:4 B4:4 B4:4 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 A4:4 B4:4 G4:4 E4:4
            G4:4 A4:2 F#4:2 E4:2 D4:2 E4:12 A4:4 A4:4 E4:4 E4:4 F#4:4 G4:2 F#4:2 E4:4
            D4:12 G4:4 A4:4 B4:4 B4:4 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 D5:4 D5:12 B4:4
            B4:12 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 A4:4 B4:4 G4:4 E4:4 G4:4 A4:2 F#4:2
            E4:2 D4:2 E4:12
        ",
    },
];
