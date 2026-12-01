use itertools::Itertools;

pub fn generator(input: &str) -> Packages {
    Packages::parse(input).expect("could not parse input")
}

pub fn part1(packages: &Packages) -> u64 {
    let best = packages.find_best_combination(3);
    best[0].iter().product()
}

pub fn part2(packages: &Packages) -> u64 {
    let best = packages.find_best_combination(4);
    best[0].iter().product()
}

pub struct Packages {
    weights: Vec<u64>,
}

impl Packages {
    fn parse(input: &str) -> Result<Packages, String> {
        let weights = input
            .lines()
            .map(|line| line.parse().map_err(|e| format!("{}", e)))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Packages { weights })
    }

    fn find_best_combination(&self, groups: u64) -> Vec<Vec<u64>> {
        let mut others = Vec::new();
        let mut collector = Vec::new();

        self.group_packages(self.weights.clone(), &mut others, &mut collector, groups);

        let result = collector
            .iter()
            .filter(|combination|combination.len() == groups as usize)
            .min_by_key(|combination| combination[0].iter().product::<u64>())
            .unwrap();
        result.to_vec()
    }

    fn group_packages(
        &self,
        weights: Vec<u64>,
        others: &mut Vec<Vec<u64>>,
        collector: &mut Vec<Vec<Vec<u64>>>,
        groups: u64,
    ) {
        if groups == 1 {
            let mut others = others.clone();
            others.push(weights);
            collector.push(others);
            return;
        }

        let group_total = weights.iter().sum::<u64>() / groups;

        for size in 1..=weights.len() {
            let combinations = self._find_combinations(&weights, group_total, size as u64);
            if combinations.is_empty() {
                continue;
            }

            if !collector.is_empty() && others.is_empty() {
                break;
            }

            for combination in combinations {
                others.push(combination.clone());
                let weights: Vec<u64> = weights
                    .iter()
                    .filter(|w| !combination.contains(w))
                    .cloned()
                    .collect();
                self.group_packages(weights, others, collector, groups - 1);
                if !collector.is_empty() {
                    return;
                }
                others.pop();
            }
        }
    }

    fn _find_combinations(&self, weights: &[u64], group_total: u64, size: u64) -> Vec<Vec<u64>> {
        weights
            .iter()
            .combinations(size as usize)
            .filter(|combination| combination.iter().map(|n| **n).sum::<u64>() == group_total)
            .map(|combination| combination.iter().map(|n| **n).collect())
            .sorted_by_key(|v: &Vec<u64>| v.iter().product::<u64>())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "1
2
3
4
5
7
8
9
10
11
";

    #[test]
    fn test_generator() {
        let p = generator(INPUT);
        assert_eq!(p.weights.len(), 10);
    }

    #[test]
    fn test_part1() {
        let p = generator(INPUT);
        assert_eq!(part1(&p), 99);
    }

    #[test]
    fn test_part2() {
        let p = generator(INPUT);
        assert_eq!(part2(&p), 44);
    }
}
