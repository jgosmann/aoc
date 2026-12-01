use crate::solvers::{Solution, Solver};
use itertools::Itertools;
use std::collections::HashMap;

struct ItemCount {
    item_id: usize,
    count: usize,
}

pub struct SolverImpl {
    sorted_item_counts: Vec<ItemCount>,
}

impl<'input> Solver<'input> for SolverImpl {
    fn new(input: &'input str) -> anyhow::Result<Self> {
        let mut counts = HashMap::new();
        for item_id in input.lines().filter_map(|line| line.parse::<usize>().ok()) {
            counts
                .entry(item_id)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
        let sorted_item_counts = counts
            .into_iter()
            .map(|(item_id, count)| ItemCount { count, item_id })
            .sorted_unstable_by_key(|item_count| item_count.count)
            .collect();
        Ok(Self { sorted_item_counts })
    }

    fn solve_part_1(&self) -> anyhow::Result<Solution> {
        let result: usize = self
            .sorted_item_counts
            .iter()
            .rev()
            .take(3)
            .map(|item_count| item_count.item_id)
            .product();
        Ok(Solution::with_description("Part 1", result.to_string()))
    }

    fn solve_part_2(&self) -> anyhow::Result<Solution> {
        let result: usize = self
            .sorted_item_counts
            .iter()
            .take(3)
            .map(|item_count| item_count.item_id)
            .product();
        Ok(Solution::with_description("Part 2", result.to_string()))
    }
}

#[cfg(test)]
mod test {
    use super::SolverImpl;
    use crate::solvers::Solver;

    #[test]
    fn test_example_part_1() -> anyhow::Result<()> {
        let solver = SolverImpl::new(include_str!("./day1-1.example"))?;
        assert_eq!(solver.solve_part_1()?.solution, "186276");
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> anyhow::Result<()> {
        let solver = SolverImpl::new(include_str!("./day1-1.example"))?;
        assert_eq!(solver.solve_part_2()?.solution, "193050");
        Ok(())
    }
}
