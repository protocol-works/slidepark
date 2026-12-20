//! What is round the slides under the hill, to the ear: the places they lead to and from are
//! heard through the wall long before they are seen.

/// What is heard `at` a fraction of the ride called `link`, by the name of the place it belongs
/// to: a room, or the `"sea"`. The hill itself is the hall's.
pub fn heard(link: &str, at: f32) -> &'static str {
    let places: &[(f32, f32, &'static str)] = match link {
        "slide-hall-whale" => &[(0.172, 0.698, "deep-end"), (0.698, 0.94, "whale")],
        "slide-whale-hall" => &[(0.105, 0.812, "whale")],
        "slide-hall-cistern" => &[(0.161, 0.936, "cistern")],
        "slide-cistern-hall" => &[(0.105, 0.812, "cistern")],
        "slide-hall-deep-end" => &[(0.156, 0.934, "deep-end")],
        "slide-deep-end-hall" => &[(0.105, 0.816, "deep-end")],
        // The sea goes down past the windows of the way home, and stays below.
        "slide-hall-greenhouse" => &[(0.175, 0.443, "deep-end"), (0.443, 0.968, "sea")],
        _ => &[],
    };
    (places.iter())
        .find(|(from, to, _)| (*from..*to).contains(&at))
        .map_or("hall", |(_, _, place)| *place)
}

#[cfg(test)]
mod tests {
    use super::heard;

    #[test]
    fn a_ride_sounds_like_the_place_it_leads_to_and_the_hill_is_the_halls() {
        assert_eq!(heard("slide-hall-cistern", 0.5), "cistern");
        assert_eq!(heard("slide-hall-whale", 0.3), "deep-end");
        assert_eq!(heard("slide-hall-whale", 0.8), "whale");
        assert_eq!(heard("slide-hall-hall", 0.5), "hall");
        for end in [0.0, 1.0] {
            assert_eq!(heard("slide-hall-greenhouse", end), "hall");
        }
        assert_eq!(heard("slide-hall-greenhouse", 0.6), "sea");
    }
}
