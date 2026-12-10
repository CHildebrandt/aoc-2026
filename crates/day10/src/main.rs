use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl grid::Obstructs for Cell {
    fn obstructs(&self) -> bool {
        match self {
            Cell::Crystal => true,
            _ => false,
        }
    }
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Cell::Path,
            '#' => Cell::Crystal,
            '@' => Cell::Robot,
            'S' => Cell::Shelter,
            _ => panic!("Invalid cell character"),
        }
    }
}

fn part1(input: &str) -> usize {
    split_double_newline(input)
        .iter()
        .map(|region| grid::Grid::from_str(*region, Cell::from))
        .map(|grid| {
            grid.areas(|a, b| a != &Cell::Crystal && b != &Cell::Crystal)
                .into_iter()
                .filter_map(|area| {
                    let start = area.iter().find(|(_, cell)| cell == &&Cell::Robot)?.0;
                    let end = area.iter().find(|(_, cell)| cell == &&Cell::Shelter)?.0;
                    grid.astar_cardinal(&start, &end)
                        .map(|(_, num_steps)| num_steps)
                })
                .sum::<usize>()
        })
        .product()
}

fn part2(input: &str) -> usize {
    0
}

fn main() {
    part1_test!(48384);
    part1_answer!(30958387200);
    //     part2_test!(0);
    //     part2_answer!(0);
}

#[test]
fn test() {
    main();
}
