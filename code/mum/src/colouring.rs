//! Proving you can colour a map without showing the colouring
//! (Goldreich, Micali and Wigderson, J. ACM 38(3), 1991). Each round Peggy
//! shuffles the colour names, seals every region's colour in an envelope,
//! and opens the two envelopes of the one border Victor picks.

use crate::commit::{Envelope, Salt, commit, opens, seeded_salt};
use crate::seeded::Seeded;

pub struct Map {
    pub names: Vec<String>,
    pub colour_names: Vec<String>,
    /// Pairs of neighbouring regions.
    pub borders: Vec<(usize, usize)>,
    /// Regions whose colour is printed on the puzzle, a Sudoku's given
    /// digits: (region, printed colour). Empty for an ordinary map.
    pub printed: Vec<(usize, u8)>,
}

/// What Victor asks for in one round.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Challenge {
    /// Open the two regions of this border.
    Border(usize),
    /// Open every printed region (only for a map with printed regions).
    Printed,
}

/// One opened envelope: the region, the colour inside and its salt.
#[derive(Clone)]
pub struct Opening {
    pub region: usize,
    pub colour: u8,
    pub salt: Salt,
}

/// Peggy's sealed colouring for one round. Only the envelopes leave her.
pub struct Sealed {
    colours: Vec<u8>,
    salts: Vec<Salt>,
    pub envelopes: Vec<Envelope>,
}

/// Everything Victor sees in one round, in order: the transcript.
pub struct Round {
    pub envelopes: Vec<Envelope>,
    pub challenge: Challenge,
    pub opened: Vec<Opening>,
}

impl Round {
    /// The round as bytes on a wire: 32 per envelope, 4 for the challenge
    /// (a border's number), 1 + 32 per opening (colour and salt).
    pub fn size(&self) -> usize {
        32 * self.envelopes.len() + 4 + 33 * self.opened.len()
    }
}

impl Map {
    pub fn colours(&self) -> usize {
        self.colour_names.len()
    }

    /// How many different challenges Victor can pick from.
    pub fn challenges(&self) -> usize {
        self.borders.len() + usize::from(!self.printed.is_empty())
    }

    /// The borders whose two regions have the same colour.
    pub fn bad_borders(&self, colouring: &[u8]) -> Vec<usize> {
        (0..self.borders.len())
            .filter(|&b| {
                let (x, y) = self.borders[b];
                colouring[x] == colouring[y]
            })
            .collect()
    }

    /// The regions Peggy must open for a challenge.
    pub fn to_open(&self, challenge: Challenge) -> Vec<usize> {
        match challenge {
            Challenge::Border(b) => vec![self.borders[b].0, self.borders[b].1],
            Challenge::Printed => self.printed.iter().map(|p| p.0).collect(),
        }
    }

    /// A map file: `colours a b c`, then one border per line (`WA NT`),
    /// or a region alone on its line if it has no neighbour.
    pub fn parse(text: &str) -> Result<Map, String> {
        let mut map = Map {
            names: Vec::new(),
            colour_names: Vec::new(),
            borders: Vec::new(),
            printed: Vec::new(),
        };
        for (i, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                [] => {}
                [w, ..] if w.starts_with('#') => {}
                ["colours", names @ ..] => {
                    map.colour_names =
                        names.iter().map(|s| s.to_string()).collect()
                }
                [r] => {
                    map.region(r);
                }
                [a, b] => {
                    let (x, y) = (map.region(a), map.region(b));
                    map.borders.push((x, y));
                }
                _ => return Err(format!("line {}: expected a border", i + 1)),
            }
        }
        if map.colour_names.len() < 2 {
            return Err("the map needs a `colours` line".into());
        }
        Ok(map)
    }

    fn region(&mut self, name: &str) -> usize {
        match self.names.iter().position(|n| n == name) {
            Some(i) => i,
            None => {
                self.names.push(name.to_string());
                self.names.len() - 1
            }
        }
    }

    /// A colouring file: one `REGION colour` line per region.
    pub fn parse_colouring(&self, text: &str) -> Result<Vec<u8>, String> {
        let mut colouring = vec![None; self.names.len()];
        for (i, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (r, c) = match words.as_slice() {
                [] => continue,
                [w, ..] if w.starts_with('#') => continue,
                [r, c] => (*r, *c),
                _ => {
                    return Err(format!(
                        "line {}: expected REGION COLOUR",
                        i + 1
                    ));
                }
            };
            let region = self.names.iter().position(|n| n == r);
            let colour = self.colour_names.iter().position(|n| n == c);
            match (region, colour) {
                (Some(r), Some(c)) => colouring[r] = Some(c as u8),
                _ => return Err(format!("line {}: unknown {r} or {c}", i + 1)),
            }
        }
        colouring
            .iter()
            .enumerate()
            .map(|(r, c)| c.ok_or(format!("no colour for {}", self.names[r])))
            .collect()
    }

    /// An n × n Sudoku (n = 4 or 9) as a map: every cell is a region, two
    /// cells that share a row, a column or a box share a border, the digits
    /// are the colours, and the given digits are printed regions.
    pub fn sudoku(n: usize, puzzle: &str) -> Result<Map, String> {
        let box_side = if n == 4 { 2 } else { 3 };
        let grid = parse_grid(n, puzzle)?;
        let unit = |c: usize| {
            let (r, col) = (c / n, c % n);
            [r, n + col, 2 * n + r / box_side * box_side + col / box_side]
        };
        let mut borders = Vec::new();
        for a in 0..n * n {
            for b in a + 1..n * n {
                if unit(a).iter().zip(unit(b)).any(|(x, y)| *x == y) {
                    borders.push((a, b));
                }
            }
        }
        Ok(Map {
            names: (0..n * n)
                .map(|c| format!("r{}c{}", c / n + 1, c % n + 1))
                .collect(),
            colour_names: (1..=n).map(|d| d.to_string()).collect(),
            borders,
            printed: (0..n * n)
                .filter(|&c| grid[c] != 0)
                .map(|c| (c, grid[c] - 1))
                .collect(),
        })
    }
}

/// n lines of n digits, `.` for empty (0); `#` lines are comments. A
/// solved grid read this way is a colouring: digit d is colour d - 1.
pub fn parse_grid(n: usize, text: &str) -> Result<Vec<u8>, String> {
    let mut cells = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        for ch in line.chars() {
            match ch.to_digit(10) {
                Some(d) if (1..=n as u32).contains(&d) => cells.push(d as u8),
                _ if ch == '.' => cells.push(0),
                _ => return Err(format!("bad cell '{ch}'")),
            }
        }
    }
    if cells.len() != n * n {
        return Err(format!("{} cells, expected {}", cells.len(), n * n));
    }
    Ok(cells)
}

/// A solved grid as a colouring: digit d becomes colour d - 1.
pub fn grid_colouring(n: usize, text: &str) -> Result<Vec<u8>, String> {
    let cells = parse_grid(n, text)?;
    if cells.contains(&0) {
        return Err("the grid has an empty cell".into());
    }
    Ok(cells.iter().map(|d| d - 1).collect())
}

/// Peggy's first move: give the colours new names at random (a shuffle),
/// then seal every region's new colour with its own fresh salt.
pub fn seal(map: &Map, colouring: &[u8], peggy: &mut Seeded) -> Sealed {
    let mut rename: Vec<u8> = (0..map.colours() as u8).collect();
    peggy.shuffle(&mut rename);
    seal_renamed(colouring, &rename, peggy)
}

/// Seal with a given renaming. `seal` passes a random one; the Peggy who
/// forgets to shuffle (section 2.5) passes "red stays red".
pub fn seal_renamed(
    colouring: &[u8],
    rename: &[u8],
    peggy: &mut Seeded,
) -> Sealed {
    let colours: Vec<u8> =
        colouring.iter().map(|&c| rename[c as usize]).collect();
    let salts: Vec<Salt> = colours.iter().map(|_| seeded_salt(peggy)).collect();
    let envelopes = colours
        .iter()
        .zip(&salts)
        .map(|(c, s)| commit(s, &[*c]))
        .collect();
    Sealed {
        colours,
        salts,
        envelopes,
    }
}

impl Sealed {
    /// Peggy opens the envelopes Victor asked for, and no others.
    pub fn open(&self, regions: &[usize]) -> Vec<Opening> {
        regions
            .iter()
            .map(|&r| Opening {
                region: r,
                colour: self.colours[r],
                salt: self.salts[r],
            })
            .collect()
    }
}

/// Victor's coin: any challenge, all equally likely.
pub fn pick(map: &Map, victor: &mut Seeded) -> Challenge {
    let i = victor.below(map.challenges());
    if i < map.borders.len() {
        Challenge::Border(i)
    } else {
        Challenge::Printed
    }
}

/// Victor's check of one round: Ok, or the first part that failed.
pub fn verdict(map: &Map, round: &Round) -> Result<(), &'static str> {
    let wanted = map.to_open(round.challenge);
    let regions: Vec<usize> = round.opened.iter().map(|o| o.region).collect();
    if regions != wanted {
        return Err("she opened other envelopes than the ones he asked for");
    }
    // Each envelope must open to the colour she names, with her salt.
    let k = map.colours() as u8;
    for o in &round.opened {
        let env = &round.envelopes[o.region];
        if o.colour >= k || !opens(env, &o.salt, &[o.colour]) {
            return Err("an envelope does not open to what she says");
        }
    }
    let c: Vec<u8> = round.opened.iter().map(|o| o.colour).collect();
    let fine = match round.challenge {
        // The two sides of the border must differ.
        Challenge::Border(_) => c[0] != c[1],
        // Printed regions: same printed digit, same colour; different
        // digits, different colours (only the names were shuffled).
        Challenge::Printed => map.printed.iter().enumerate().all(|(i, p)| {
            map.printed
                .iter()
                .enumerate()
                .all(|(j, q)| (p.1 == q.1) == (c[i] == c[j]))
        }),
    };
    if fine {
        Ok(())
    } else if round.challenge == Challenge::Printed {
        Err("the printed digits do not match")
    } else {
        Err("both sides of the border have the same colour")
    }
}

pub fn check(map: &Map, round: &Round) -> bool {
    verdict(map, round).is_ok()
}

/// One real round between Peggy, who holds a colouring, and Victor.
pub fn round(
    map: &Map,
    colouring: &[u8],
    peggy: &mut Seeded,
    victor: &mut Seeded,
) -> Round {
    let sealed = seal(map, colouring, peggy);
    let challenge = pick(map, victor);
    let opened = sealed.open(&map.to_open(challenge));
    Round {
        envelopes: sealed.envelopes,
        challenge,
        opened,
    }
}

/// The simulator: Victor alone, with no colouring, fakes a round. He picks
/// the challenge first, the way he always does, and then seals colours
/// that are sure to pass it: two different colours on that border, and
/// colour 0 in every other envelope, which nobody will ever open.
pub fn fake(map: &Map, victor: &mut Seeded, faker: &mut Seeded) -> Round {
    let challenge = pick(map, victor);
    let k = map.colours();
    let mut colours = vec![0u8; map.names.len()];
    match challenge {
        Challenge::Border(b) => {
            let (x, y) = map.borders[b];
            let first = faker.below(k);
            // any colour but the first, each equally likely
            let second = (first + 1 + faker.below(k - 1)) % k;
            colours[x] = first as u8;
            colours[y] = second as u8;
        }
        Challenge::Printed => {
            let mut rename: Vec<u8> = (0..k as u8).collect();
            faker.shuffle(&mut rename);
            for &(r, c) in &map.printed {
                colours[r] = rename[c as usize];
            }
        }
    }
    let identity: Vec<u8> = (0..k as u8).collect();
    let sealed = seal_renamed(&colours, &identity, faker);
    let opened = sealed.open(&map.to_open(challenge));
    Round {
        envelopes: sealed.envelopes,
        challenge,
        opened,
    }
}

/// The fewest rounds that leave a cheat with one bad challenge out of
/// `challenges` a chance of at most 1 in `odds` of passing every round.
pub fn rounds_needed(challenges: usize, odds: f64) -> u64 {
    let pass = 1.0 - 1.0 / challenges as f64;
    let mut n = (odds.ln() / -pass.ln()).floor() as u64;
    // The logarithms are rounded: step to the exact boundary.
    while pass.powf(n as f64) * odds > 1.0 {
        n += 1;
    }
    while n > 0 && pass.powf((n - 1) as f64) * odds <= 1.0 {
        n -= 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    const AUSTRALIA: &str = include_str!("../../ch02-envelopes/australia.txt");
    const PEGGY: &str =
        include_str!("../../ch02-envelopes/australia-peggy.txt");
    const NEVADA: &str = include_str!("../../ch02-envelopes/nevada.txt");
    const CHEAT: &str = include_str!("../../ch02-envelopes/nevada-cheat.txt");
    const MINI: &str = include_str!("../../ch02-envelopes/mini.txt");
    const MINI_PEGGY: &str =
        include_str!("../../ch02-envelopes/mini-peggy.txt");

    #[test]
    fn australia_has_8_regions_and_10_borders() {
        let map = Map::parse(AUSTRALIA).unwrap();
        assert_eq!((map.names.len(), map.borders.len()), (8, 10));
        let c = map.parse_colouring(PEGGY).unwrap();
        assert!(map.bad_borders(&c).is_empty());
    }

    #[test]
    fn a_real_colouring_passes_every_round() {
        let map = Map::parse(AUSTRALIA).unwrap();
        let c = map.parse_colouring(PEGGY).unwrap();
        let (mut p, mut v) = (Seeded::new(1), Seeded::new(2));
        assert!(
            (0..1000).all(|_| check(&map, &round(&map, &c, &mut p, &mut v)))
        );
    }

    #[test]
    fn nevada_cannot_be_coloured_with_three() {
        let map = Map::parse(NEVADA).unwrap();
        let n = map.names.len() as u32;
        let best = (0..3u32.pow(n))
            .map(|mut x| {
                let c: Vec<u8> = (0..n)
                    .map(|_| {
                        let d = (x % 3) as u8;
                        x /= 3;
                        d
                    })
                    .collect();
                map.bad_borders(&c).len()
            })
            .min();
        assert_eq!(best, Some(1));
        let cheat = map.parse_colouring(CHEAT).unwrap();
        assert_eq!(map.bad_borders(&cheat).len(), 1);
    }

    #[test]
    fn the_cheat_fails_only_on_the_bad_border() {
        let map = Map::parse(NEVADA).unwrap();
        let c = map.parse_colouring(CHEAT).unwrap();
        let bad = map.bad_borders(&c)[0];
        let (mut p, mut v) = (Seeded::new(3), Seeded::new(4));
        for _ in 0..1000 {
            let r = round(&map, &c, &mut p, &mut v);
            assert_eq!(check(&map, &r), r.challenge != Challenge::Border(bad));
        }
    }

    #[test]
    fn a_swapped_envelope_is_refused() {
        let map = Map::parse(AUSTRALIA).unwrap();
        let c = map.parse_colouring(PEGGY).unwrap();
        let (mut p, mut v) = (Seeded::new(5), Seeded::new(6));
        let mut r = round(&map, &c, &mut p, &mut v);
        // Peggy claims a different colour for an envelope she sealed.
        r.opened[0].colour = (r.opened[0].colour + 1) % 3;
        assert!(!check(&map, &r));
    }

    #[test]
    fn every_fake_passes_victors_check() {
        let map = Map::parse(AUSTRALIA).unwrap();
        let (mut v, mut f) = (Seeded::new(7), Seeded::new(8));
        assert!((0..1000).all(|_| check(&map, &fake(&map, &mut v, &mut f))));
        let sudoku = Map::sudoku(4, MINI).unwrap();
        assert!(
            (0..1000).all(|_| check(&sudoku, &fake(&sudoku, &mut v, &mut f)))
        );
    }

    #[test]
    fn sudoku_maps_have_56_and_810_borders() {
        let mini = Map::sudoku(4, MINI).unwrap();
        assert_eq!((mini.names.len(), mini.borders.len()), (16, 56));
        assert_eq!(mini.printed.len(), 5);
        let c = grid_colouring(4, MINI_PEGGY).unwrap();
        assert!(mini.bad_borders(&c).is_empty());
        let empty = ".........\n".repeat(9);
        let big = Map::sudoku(9, &empty).unwrap();
        assert_eq!((big.names.len(), big.borders.len()), (81, 810));
    }

    #[test]
    fn printed_regions_must_keep_their_pattern() {
        let mini = Map::sudoku(4, MINI).unwrap();
        // A proper colouring that ignores the givens: every digit moved
        // up by one. Only the givens check can catch it.
        let c: Vec<u8> = grid_colouring(4, MINI_PEGGY)
            .unwrap()
            .iter()
            .map(|d| (d + 1) % 4)
            .collect();
        assert!(mini.bad_borders(&c).is_empty());
        // Moving every digit up by one is itself a renaming, so it passes:
        // the pattern of the givens is all Victor can check, and all he
        // needs. Swap two cells instead to break the pattern.
        let mut wrong = grid_colouring(4, MINI_PEGGY).unwrap();
        wrong.swap(0, 1); // r1c1 and r1c2 trade digits
        let sealed = seal(&mini, &wrong, &mut Seeded::new(9));
        let r = Round {
            opened: sealed.open(&mini.to_open(Challenge::Printed)),
            envelopes: sealed.envelopes,
            challenge: Challenge::Printed,
        };
        assert!(!check(&mini, &r));
    }

    #[test]
    fn rounds_for_one_in_a_million() {
        assert_eq!(rounds_needed(2, 1_048_576.0), 20);
        assert_eq!(rounds_needed(10, 1e6), 132);
        assert_eq!(rounds_needed(810, 2f64.powi(40)), 22_445);
    }
}
