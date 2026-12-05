use std::str::FromStr;

use crate::Problem;

#[derive(PartialEq, Eq)]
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

impl Problem for Day04 {
    fn part1(&self) -> usize {
        let mut count = 0;
        for barcode in &self.barcodes {
            let n = barcode.len();
            count += (1..n)
                .find(|&m| {
                    let mut pat = vec![None; m];
                    (0..n - m).all(|i| match (&barcode[i], &barcode[i + m]) {
                        (Some(a), Some(b)) if a != b => false,
                        (Some(a), _) | (_, Some(a)) => pat[i % m].replace(a).is_none_or(|x| x == a),
                        _ => true,
                    })
                })
                .unwrap_or(n);
        }
        count
    }

    fn part2(&self) -> usize {
        0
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
        assert_eq!(part2(""), 0);
    }
}
