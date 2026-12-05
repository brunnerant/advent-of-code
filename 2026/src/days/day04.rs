use std::str::FromStr;

use crate::Problem;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

pub type Barcode = Vec<Option<Color>>;

pub struct Day04 {
    pub barcodes: Vec<Barcode>,
}

impl FromStr for Day04 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut barcodes = Vec::new();
        for line in input.lines() {
            let barcode = line
                .chars()
                .map(|c| match c {
                    'r' => Ok(Some(Color::Red)),
                    'o' => Ok(Some(Color::Orange)),
                    'y' => Ok(Some(Color::Yellow)),
                    'g' => Ok(Some(Color::Green)),
                    'b' => Ok(Some(Color::Blue)),
                    'v' => Ok(Some(Color::Violet)),
                    '?' => Ok(None),
                    _ => Err(format!("unexpected character '{c}' in barcode")),
                })
                .collect::<Result<Vec<_>, String>>()?;
            barcodes.push(barcode);
        }
        Ok(Self { barcodes })
    }
}

fn min_repeated_pattern(string: &[Option<Color>]) -> Vec<Option<Color>> {
    let n = string.len();
    (1..n)
        .find_map(|m| {
            let mut pat = vec![None; m];
            (0..n - m)
                .all(|i| match (string[i], string[i + m]) {
                    (Some(a), Some(b)) if a != b => false,
                    (Some(a), _) | (_, Some(a)) => pat[i % m].replace(a).is_none_or(|x| x == a),
                    _ => true,
                })
                .then_some(pat)
        })
        .unwrap_or_else(|| string.to_vec())
}

impl Problem for Day04 {
    fn part1(&self) -> usize {
        self.barcodes
            .iter()
            .map(|b| min_repeated_pattern(b).len())
            .sum()
    }

    fn part2(&self) -> usize {
        let barcode: Vec<_> = self.barcodes.iter().flatten().copied().collect();
        min_repeated_pattern(&barcode).len()
    }
}

#[cfg(test)]
mod tests {
    use super::Day04;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<Day04>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<Day04>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
            ),
            16
        );
    }
}
