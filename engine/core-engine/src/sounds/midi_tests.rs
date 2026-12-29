use super::*;

/// Ports `keys` and `synth`, with access granted.
fn host() -> Midi {
    let mut midi = Midi::default();
    let (inputs, outputs) = (["keys".to_string()], ["synth".to_string()]);
    midi.prefer(None, Some(&inputs), Some(&outputs)).unwrap();
    assert!(!midi.output("synth"), "access is not granted yet");
    midi.request();
    midi
}

fn segment(at: f64, beat: f64, bpm: f64) -> Segment {
    Segment { at, beat, bpm }
}

fn times(midi: &Midi, bytes: &[u8]) -> Vec<f64> {
    let sent = midi.sent.iter().filter(|m| m.bytes == bytes);
    sent.map(|m| (m.at * 1e6).round() / 1e6).collect()
}

fn note() -> Note {
    Note {
        output: "synth".into(),
        channel: 9,
        key: 36,
        velocity: 100,
        beats: 0.5,
    }
}

const ON: [u8; 3] = [0x99, 36, 100];
const OFF: [u8; 3] = [0x89, 36, 0];

#[test]
fn only_connected_ports_with_access_carry_a_clock() {
    let mut midi = host();
    midi.check("keys", "").unwrap();
    midi.check("", "synth").unwrap();
    for (clock, clock_out) in [("keys", "synth"), ("other", ""), ("", "other")] {
        assert!(midi.check(clock, clock_out).is_err());
    }
    midi.prefer(None, None, Some(&[])).unwrap();
    assert_eq!(midi.ports.outputs, [("synth".into(), false)]);
    assert!(midi.check("", "synth").is_err());
    midi.prefer(Some("denied"), None, None).unwrap();
    midi.request();
    assert!(midi.check("keys", "").is_err());
    let twice = ["a".to_string(), "a".to_string()];
    assert!(midi.prefer(None, Some(&twice), None).is_err());
    assert!(midi.prefer(Some("maybe"), None, None).is_err());
}

#[test]
fn start_falls_on_the_next_tick_and_continue_on_a_song_position() {
    let mut midi = host();
    midi.follow = Some(Follow::new("keys", 120., 0.));
    for i in 1..=60 {
        let at = 25. * f64::from(i);
        midi.receive("keys", at, &[(at, vec![0xf8])]).unwrap();
    }
    midi.receive("keys", 1505., &[(1505., vec![0xfa])]).unwrap();
    let start = |at, beat| Heard::Start { at, beat };
    assert_eq!(midi.heard, [start(1525., 0.)]);
    let follow = midi.follow.as_ref().unwrap();
    assert_eq!((follow.tempo(), follow.position()), (100., 0.));

    // A delivery that is refused is not heard in part.
    midi.heard.clear();
    let late = [(1510., vec![0xf8]), (1505., vec![0xf8])];
    assert!(midi.receive("keys", 1510., &late).is_err());
    assert_eq!(midi.follow.as_ref().unwrap().position(), 0.);
    // Nor is one that is older than the Start before it.
    let old = [(1502., vec![0xf8])];
    assert!(midi.receive("keys", 1510., &old).is_err());

    let mut hear = |at, bytes: &[&[u8]]| {
        let packets: Vec<_> = bytes.iter().map(|b| (at, b.to_vec())).collect();
        midi.receive("keys", at, &packets).unwrap();
        *midi.heard.last().unwrap()
    };
    // Two ticks, and Stop holds the clock there.
    hear(1525., &[&[0xf8]]);
    assert_eq!(hear(1550., &[&[0xf8], &[0xfc]]), Heard::Stop);
    assert_eq!(hear(1560., &[&[0xfb]]), start(1575., 2. / 24.));
    // Song Position counts sixteenths, and is ignored while the clock runs.
    hear(1570., &[&[0xf2, 0, 0]]);
    let jump: [&[u8]; 3] = [&[0xfc], &[0xf2, 4, 1], &[0xfb]];
    assert_eq!(hear(1600., &jump), start(1600., 33.));
}

#[test]
fn a_clock_has_24_ticks_a_beat_and_stops_after_the_last_one_handed() {
    let mut midi = host();
    midi.clock_to("synth", 0., 0.);
    midi.ticks(segment(0., 0., 125.), 480.).unwrap();
    assert_eq!(times(&midi, &[0xfa]), [0.]);
    let ticks: Vec<_> = (0..24).map(|i| f64::from(i) * 20.).collect();
    assert_eq!(times(&midi, &[0xf8]), ticks);
    midi.retract(50., true);
    assert_eq!(times(&midi, &[0xf8]), ticks[..6]);
    assert_eq!(times(&midi, &[0xfc]), [100.]);

    // One that is taken back before its Start is handed never started.
    midi.clock_to("synth", -24., 200.);
    midi.ticks(segment(200., -1., 125.), 1200.).unwrap();
    midi.retract(300., true);
    assert_eq!(times(&midi, &[0xfa]), [0.]);
    assert_eq!(times(&midi, &[0xfc]), [100.]);
}

/// A device counts ticks, so an edit neither repeats nor leaves out one.
#[test]
fn a_new_tempo_goes_on_from_the_tick_it_takes_back() {
    let mut midi = host();
    midi.clock_to("synth", 0., 0.);
    midi.ticks(segment(0., 0., 125.), 1000.).unwrap();
    midi.retract(205., false);
    let edit = segment(205., 205. / 480., 60.);
    midi.ticks(edit, 1205.).unwrap();
    let numbers = midi.sent.iter().filter_map(|m| match m.part {
        Part::Tick(tick) => Some(tick),
        _ => None,
    });
    let numbers: Vec<_> = numbers.collect();
    assert_eq!(numbers, (0..numbers.len() as i64).collect::<Vec<_>>());
    assert_eq!(times(&midi, &[0xfa]), [0.]);
    // Another output takes the clock over, and the first one hears Stop.
    midi.clock_to("other", 0., 300.);
    assert_eq!(times(&midi, &[0xfc]).len(), 1);
    assert_eq!(midi.sender.as_ref().unwrap().tick, 14);
}

#[test]
fn a_note_that_is_handed_ends() {
    let mut midi = host();
    let place = |beat| (beat, 128);
    midi.note(&note(), place(0.), (0., 250.), None).unwrap();
    // The same key again ends the first note there, until it is taken back.
    midi.note(&note(), place(1.), (100., 350.), None).unwrap();
    assert_eq!(times(&midi, &OFF), [100., 350.]);
    midi.retract(20., false);
    assert_eq!(
        (times(&midi, &ON), times(&midi, &OFF)),
        (vec![0.], vec![250.])
    );
    midi.retract(40., true);
    assert_eq!(times(&midi, &OFF), [40.]);
}

/// A step that an edit puts before another one changes that one's place in the track.
#[test]
fn a_handed_note_whose_step_has_moved_is_sent_once() {
    let mut midi = host();
    midi.note(&note(), (1., 128), (500., 750.), None).unwrap();
    midi.retract(470., false);
    midi.note(&note(), (1., 129), (500., 750.), Some(470.))
        .unwrap();
    assert_eq!(times(&midi, &ON), [500.]);
}

#[test]
fn a_full_record_ends_its_clock() {
    let mut midi = host();
    midi.clock_to("synth", 0., 0.);
    assert!(midi.ticks(segment(0., 0., 125.), 2e6).is_err());
    midi.retract(40., true);
    assert_eq!(times(&midi, &[0xfc]), [80.]);
}

#[test]
fn an_edit_sends_a_handed_note_once() {
    let mut midi = host();
    for (beat, at) in [(1., 500.), (2., 1000.)] {
        midi.note(&note(), (beat, 128), (at, at + 250.), None)
            .unwrap();
    }
    midi.retract(960., false);
    midi.note(&note(), (2., 128), (980., 1230.), Some(960.))
        .unwrap();
    assert_eq!(times(&midi, &ON), [500., 1000.]);
    // Another key on that beat is another note.
    let other = Note { key: 38, ..note() };
    midi.note(&other, (2., 129), (980., 1230.), Some(960.))
        .unwrap();
    assert_eq!(times(&midi, &[0x99, 38, 100]), [980.]);
    // So is the same key of two tracks that the edit adds.
    for id in [256, 384] {
        midi.note(&note(), (2.1, id), (990., 1230.), Some(960.))
            .unwrap();
    }
    assert_eq!(times(&midi, &ON), [500., 1000., 990., 990.]);
}
