use super::*;
use crate::binding::DateTime;

const LONDON: Place = Place { lat: 51.51, lon: -0.13 };
const TROMSO: Place = Place { lat: 69.65, lon: 18.96 };
fn at(text: &str) -> i64 { DateTime::parse(text, 0).unwrap().unix() }

/// Within three minutes of the times almanacs print.
fn assert_day(place: Place, midnight: &str, rise: &str, set: &str) {
    let Sun::Moves { rise: Some(r), set: Some(s) } = day(place, at(midnight)) else { panic!("{midnight}: {:?}", day(place, at(midnight))) };
    let close = |got: i64, wanted: &str| assert!((got - at(wanted)).abs() <= 180, "{midnight}: {} instead of {wanted}", DateTime::from_unix(got, 0).hour * 100 + DateTime::from_unix(got, 0).minute);
    close(r, rise);
    close(s, set);
}

#[test]
fn known_cities() {
    assert_day(LONDON, "2024-06-21T00:00", "2024-06-21T03:43", "2024-06-21T20:21");
    assert_day(LONDON, "2024-12-21T00:00", "2024-12-21T08:04", "2024-12-21T15:53");
    // New York and Sydney, from their own midnight.
    assert_day(Place { lat: 40.71, lon: -74.01 }, "2024-12-21T05:00", "2024-12-21T12:17", "2024-12-21T21:32");
    assert_day(Place { lat: -33.87, lon: 151.21 }, "2024-12-20T13:00", "2024-12-20T18:41", "2024-12-21T09:05");
}

#[test]
fn north_of_the_polar_circle() {
    assert_eq!(day(TROMSO, at("2024-06-20T22:00")), Sun::AlwaysUp);
    assert_eq!(day(TROMSO, at("2024-12-20T23:00")), Sun::AlwaysDown);
    assert_eq!(next_change(TROMSO, at("2024-06-21T00:00")), None);
    assert!(is_up(TROMSO, at("2024-06-21T00:00")) && !is_up(TROMSO, at("2024-12-21T11:00")));
    assert_day(TROMSO, "2024-03-19T23:00", "2024-03-20T04:41", "2024-03-20T17:01");
    // No day of a year makes it stumble, not even the first and last with a night.
    for n in 0..366 { let from = at("2024-01-01T00:00") + n * 86_400; if let Sun::Moves { rise, set } = day(TROMSO, from) { assert!(rise.is_some() || set.is_some()); } }
}

#[test]
fn the_answer_is_already_on_the_other_side() {
    for n in 0..500 {
        let now = at("2025-03-01T00:00") + n * 5000;
        let next = next_change(LONDON, now).unwrap();
        assert!(next > now && is_up(LONDON, next) != is_up(LONDON, now) && is_up(LONDON, next - 1) == is_up(LONDON, now));
    }
}

#[test]
fn a_country_gives_a_place() {
    let spain = Place { lat: 40.0, lon: -4.0 };
    assert_eq!(Place::of_country("ES", Some(spain), 60), Some(spain));
    // The middle of a wide country can be hours off.
    assert_eq!(Place::of_country("US", Some(Place { lat: 39.8, lon: -98.5 }), -480), Some(Place { lat: 38.0, lon: -120.0 }));
    assert_eq!(Place::of_country("AU", None, 480), Some(Place { lat: -33.0, lon: 120.0 }));
    assert_eq!(Place::of_country("XX", None, 0), None);
    assert!(Place::new(91.0, 0.0).is_none() && Place::new(f64::NAN, 0.0).is_none());
}
