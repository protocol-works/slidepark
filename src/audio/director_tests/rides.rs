//! The slides and the tram, to the ear.

use super::super::super::observe::Ride;
use super::*;
use crate::links::LINKS;

#[test]
fn a_slide_splashes_once_into_its_pool_and_the_tram_rings_its_bell() {
    let mut director = Director::default();
    let mut ride = Ride {
        link: 0,
        tram: false,
        under: false,
        speed: 10.0,
        max_speed: 15.0,
        s: 0.0,
        remaining: 20.0,
        splash: 9.0,
        office: 0.0,
        called: false,
        heard: "hall",
    };
    let mut snap = Snapshot {
        place: Where::Ride(ride),
        ..Snapshot::default()
    };
    let mut splashes = 0;
    for _ in 0..200 {
        ride.s += 0.1;
        ride.remaining = (ride.remaining - 0.1).max(0.0);
        snap.place = Where::Ride(ride);
        splashes += count(&run(&mut director, &mut snap, 1), Sound::RideSplash);
    }
    assert_eq!(splashes, 1);
    assert_eq!(
        director.mix.loops[0].gain, 0.0,
        "the flume is quiet in the pool"
    );

    let mut director = Director::default();
    let mut snap = walking(3, "depot");
    run(&mut director, &mut snap, 2);
    snap.place = Where::Ride(Ride {
        tram: true,
        under: false,
        speed: 0.2,
        max_speed: 8.0,
        ..ride
    });
    let cues = run(&mut director, &mut snap, 120);
    assert_eq!(count(&cues, Sound::TramDoor), 1);
    assert_eq!(count(&cues, Sound::TramBell), 1);
}

#[test]
fn under_the_hill_there_are_no_crickets() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    snap.place = Where::Ride(Ride {
        link: 5,
        tram: false,
        under: true,
        speed: 6.0,
        max_speed: 9.0,
        s: 1.0,
        remaining: 60.0,
        splash: 0.0,
        office: 0.0,
        called: false,
        heard: "hall",
    });
    run(&mut director, &mut snap, 300);
    assert_eq!(director.mix.beds[HILLSIDE_BED], 0.0);
    assert!(director.mix.beds[HALL_BED] > 0.0);
    // The sea is heard through the tube before the ride is over.
    if let Where::Ride(ride) = &mut snap.place {
        ride.heard = "sea";
    }
    run(&mut director, &mut snap, 300);
    assert_eq!(director.mix.beds[HALL_BED], 0.0);
    assert!(director.mix.beds[super::super::zones::bed("sea")] > 0.0);
}

#[test]
fn what_goes_by_on_a_slide_is_heard_once_however_fast_somebody_is() {
    let link = |name| LINKS.iter().position(|l| l.name == name).expect("a link");
    for (name, sound, times) in [
        ("slide-hall-hall", Sound::StepBare, 10),
        ("slide-hall-whale", Sound::StepWood, 9),
        ("slide-cistern-hall", Sound::Drip, 8),
        ("slide-deep-end-hall", Sound::DuckSqueak, 7),
        ("slide-observatory-hall", Sound::Drip, 0),
    ] {
        for speed in [4.0, 13.0] {
            let mut director = Director::default();
            let mut snap = walking(4, "hall");
            let (mut heard, mut s) = (0, 0.0);
            while s < 80.0 {
                snap.place = Where::Ride(Ride {
                    link: link(name),
                    tram: false,
                    under: true,
                    speed,
                    max_speed: 14.0,
                    s,
                    remaining: 80.0 - s,
                    splash: 0.0,
                    office: 0.0,
                    called: false,
                    heard: "hall",
                });
                heard += count(&run(&mut director, &mut snap, 1), sound);
                s += speed * DT;
            }
            assert_eq!(heard, times, "{name} at {speed} m/s");
        }
    }
}

#[test]
fn the_sign_in_the_office_clicks_off_and_rings_whoever_waits_in() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    let ride = |called| {
        Where::Ride(Ride {
            link: 5,
            tram: false,
            under: true,
            speed: 6.0,
            max_speed: 9.0,
            s: if called { 44.2 } else { 43.0 },
            remaining: 60.0,
            splash: 0.0,
            office: 0.9,
            called,
            heard: "hall",
        })
    };
    snap.place = ride(false);
    let before = run(&mut director, &mut snap, 60);
    assert_eq!(count(&before, Sound::BellRing), 0);
    snap.place = ride(true);
    let first = run(&mut director, &mut snap, 6);
    assert_eq!(
        (
            count(&first, Sound::ToyClick),
            count(&first, Sound::BellRing)
        ),
        (1, 0),
        "it goes out before it rings"
    );
    let after = run(&mut director, &mut snap, 240);
    assert_eq!(
        (
            count(&after, Sound::ToyClick),
            count(&after, Sound::BellRing)
        ),
        (0, 2)
    );
}
