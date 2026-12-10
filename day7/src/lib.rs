use std::collections::HashMap;

pub fn part1(locations: &HashMap<String, Location>) -> (i64, i64) {
    if let Some(Location::Coord(_, x, y)) = locations.get("SHOVEL") {
        (*x, *y)
    } else {
        panic!("impossible")
    }
}

pub fn part2(locations: &HashMap<String, Location>) -> (i64, i64) {
    if let Some(Location::Coord(_, x, y)) = locations.get("X") {
        (*x, *y)
    } else {
        panic!("oops")
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Location {
    Coord(String, i64, i64),
    Distance(String, i64, i64, String),
    Between(String, String, String),
}

impl Location {
    fn new_coord(name: String, coords: &str) -> Location {
        let mut coords = coords.split(",").map(|s| s.parse::<i64>().unwrap());
        Location::Coord(name, coords.next().unwrap(), coords.next().unwrap())
    }

    fn new_between(x: String, y: String, z: String) -> Location {
        Location::Between(x, y, z)
    }

    fn new_distance(name: String, input: &str, location: String) -> Location {
        let mut coords = input.split(",").map(|s| s.parse::<i64>().unwrap());
        Location::Distance(
            name,
            coords.next().unwrap(),
            coords.next().unwrap(),
            location,
        )
    }
}

pub fn parse_input(input: &str) -> Vec<Location> {
    let mut result = vec![];

    for line in input.lines() {
        let words = line.split_whitespace().collect::<Vec<&str>>();

        let name = words[0];

        result.push(match words[2] {
            "at" => Location::new_coord(name.to_string(), words[3]),
            "between" => {
                Location::new_between(words[3].to_string(), name.to_string(), words[5].to_string())
            }
            _ => Location::new_distance(name.to_string(), words[2], words[4].to_string()),
        });
    }

    result
}

pub fn resolve_locations(locations: Vec<Location>) -> (HashMap<String, Location>, Vec<Location>) {
    let mut resolved = resolve_coordinate_locations(&locations);
    let mut unresolved_offsets = resolve_offset_locations(&locations, &mut resolved);
    let mut unresolved_betweens = resolve_between_locations(&locations, &mut resolved);
    let mut attempts = 0;

    while attempts < 10 && (unresolved_offsets.len() > 0 || unresolved_betweens.len() > 0) {
        unresolved_offsets = resolve_offset_locations(&unresolved_offsets, &mut resolved);
        unresolved_betweens = resolve_between_locations(&unresolved_betweens, &mut resolved);
        attempts += 1;
    }

    let mut r = resolved.keys().collect::<Vec<&String>>();
    r.sort();
    println!("{:?}", r);
    println!("{unresolved_offsets:?}");
    println!("{unresolved_betweens:?}");

    let mut unresolved = unresolved_offsets;
    unresolved.append(&mut unresolved_betweens);

    (resolved, unresolved)
}

fn resolve_coordinate_locations(locations: &Vec<Location>) -> HashMap<String, Location> {
    let mut result = HashMap::new();

    let coords = locations.iter().filter(|l| match l {
        Location::Coord(..) => true,
        _ => false,
    });

    for location in coords {
        let Location::Coord(n, _, _) = location else {
            panic!("impossible")
        };

        result.insert(n.to_string(), location.clone());
    }

    result
}

fn resolve_offset_locations(
    locations: &Vec<Location>,
    resolved: &mut HashMap<String, Location>,
) -> Vec<Location> {
    let offsets = locations.iter().filter_map(|l| match l {
        Location::Distance(name, dx, dy, src) => Some((name, dx, dy, src)),
        _ => None,
    });
    let mut unresolved = Vec::new();

    for (name, dx, dy, src) in offsets {
        match resolved.get(src) {
            Some(Location::Coord(_, x, y)) => {
                resolved.insert(
                    name.to_string(),
                    Location::Coord(name.to_string(), x + dx, y + dy),
                );
            }
            _ => unresolved.push(Location::Distance(
                name.to_string(),
                *dx,
                *dy,
                src.to_string(),
            )),
        }
    }

    unresolved
}

fn resolve_between_locations(
    locations: &Vec<Location>,
    resolved: &mut HashMap<String, Location>,
) -> Vec<Location> {
    let betweens = locations.iter().filter_map(|l| match l {
        Location::Between(a, b, c) => Some((a, b, c)),
        _ => None,
    });

    let mut unresolved = Vec::new();

    for (a, b, c) in betweens {
        let a_loc = resolved.get(a);
        let b_loc = resolved.get(b);
        let c_loc = resolved.get(c);

        match (a_loc, b_loc, c_loc) {
            (Some(Location::Coord(_, x1, y1)), None, Some(Location::Coord(_, x2, y2))) => {
                resolved.insert(
                    b.to_string(),
                    Location::Coord(b.to_string(), (x1 + x2) / 2, (y1 + y2) / 2),
                );
            }
            (Some(Location::Coord(_, x1, y1)), Some(Location::Coord(_, x2, y2)), None) => {
                resolved.insert(
                    c.to_string(),
                    Location::Coord(c.to_string(), x2 + x2 - x1, y2 + y2 - y1),
                );
            }
            (None, Some(Location::Coord(_, x1, y1)), Some(Location::Coord(_, x2, y2))) => {
                resolved.insert(
                    a.to_string(),
                    Location::Coord(a.to_string(), x1 - (x2 - x1), y1 - (y2 - y1)),
                );
            }
            _ => unresolved.push(Location::new_between(
                a.to_string(),
                b.to_string(),
                c.to_string(),
            )),
        }
    }

    unresolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let test = "A is at 10606,13707\nB is +17,-161 from A\n\
        C is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\n\
        SHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";

        let expected = vec![
            Location::Coord("A".to_string(), 10606, 13707),
            Location::Distance("B".to_string(), 17, -161, "A".to_string()),
            Location::Distance("C".to_string(), -91, 60, "D".to_string()),
            Location::Coord("E".to_string(), 10379, 13888),
            Location::Distance("G".to_string(), 0, 0, "H".to_string()),
            Location::Between("F".to_string(), "SHOVEL".to_string(), "C".to_string()),
            Location::Coord("F".to_string(), 9960, 13817),
            Location::Between("E".to_string(), "D".to_string(), "B".to_string()),
        ];

        let result = parse_input(test);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_resolve_locations() {
        let locations = vec![
            Location::Coord("A".to_string(), 10606, 13707),
            Location::Distance("B".to_string(), 17, -161, "A".to_string()),
            Location::Distance("C".to_string(), -91, 60, "D".to_string()),
            Location::Coord("E".to_string(), 10379, 13888),
            Location::Distance("G".to_string(), 0, 0, "H".to_string()),
            Location::Between("F".to_string(), "SHOVEL".to_string(), "C".to_string()),
            Location::Coord("F".to_string(), 9960, 13817),
            Location::Between("E".to_string(), "D".to_string(), "B".to_string()),
        ];

        let mut expect_resolved = HashMap::new();
        expect_resolved.insert(
            "A".to_string(),
            Location::Coord("A".to_string(), 10606, 13707),
        );
        expect_resolved.insert(
            "B".to_string(),
            Location::Coord("B".to_string(), 10623, 13546),
        );
        expect_resolved.insert(
            "C".to_string(),
            Location::Coord("C".to_string(), 10410, 13777),
        );
        expect_resolved.insert(
            "D".to_string(),
            Location::Coord("D".to_string(), 10501, 13717),
        );
        expect_resolved.insert(
            "E".to_string(),
            Location::Coord("E".to_string(), 10379, 13888),
        );
        expect_resolved.insert(
            "F".to_string(),
            Location::Coord("F".to_string(), 9960, 13817),
        );
        expect_resolved.insert(
            "SHOVEL".to_string(),
            Location::Coord("SHOVEL".to_string(), 10185, 13797),
        );

        let expect_unresolved = vec![Location::Distance("G".to_string(), 0, 0, "H".to_string())];

        let (resolved, unresolved) = resolve_locations(locations);
        assert_eq!(expect_resolved, resolved);
        assert_eq!(expect_unresolved, unresolved);
    }

    #[test]
    fn test_get_location() {
        let locations = vec![
            Location::Coord("A".to_string(), 10606, 13707),
            Location::Distance("B".to_string(), 17, -161, "A".to_string()),
            Location::Distance("C".to_string(), -91, 60, "D".to_string()),
            Location::Coord("E".to_string(), 10379, 13888),
            Location::Distance("G".to_string(), 0, 0, "H".to_string()),
            Location::Between("F".to_string(), "SHOVEL".to_string(), "C".to_string()),
            Location::Coord("F".to_string(), 9960, 13817),
            Location::Between("E".to_string(), "D".to_string(), "B".to_string()),
        ];

        // assert_eq!((10185, 13797), get_location("SHOVEL", &mut locations))
    }
}
