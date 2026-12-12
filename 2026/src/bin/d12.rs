use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter::zip;
use std::ops::Add;

fn main() {
    assert_eq!((19472200, ()), run(EX));
    assert_eq!((960306442706122, ()), run(IN));
    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

type Point = (i64, i64);
type GridConcrete = HashMap<Point, bool>;
type GridTemplate = HashMap<Point, char>;

struct Workshop {
    templates: HashMap<char, GridTemplate>,
    concretes: HashMap<char, GridConcrete>,
    width: i64,
    height: i64,
}

fn run(input: &str) -> (usize, ()) {
    let mut templates = HashMap::new();
    let mut concretes = HashMap::new();

    let mut width = 0;
    let mut height = 0;

    for room in input.split("\n\n\n") {
        let blocks = room.split("\n\n").collect::<Vec<_>>();

        let name = blocks[0].chars().nth(6).unwrap();
        let template = blocks[1];
        let concrete = blocks[2];

        width = template.find('\n').unwrap() as i64;
        height = template.len() as i64 / width;

        templates.insert(
            name,
            zip(0.., template.lines())
                .flat_map(|(r, l)| zip(0.., l.chars()).map(move |(c, x)| ((r, c), x)))
                .collect::<HashMap<_, _>>(),
        );

        let grid = zip(0.., concrete.lines())
            .flat_map(|(r, l)| zip(0.., l.as_bytes()).map(move |(c, &b)| ((r, c), b == b'.')))
            .collect::<HashMap<_, _>>();

        concretes.insert(name, grid);
    }

    let workshop = Workshop {
        templates,
        concretes,
        width,
        height,
    };

    let p1 = shortest_path(
        &mut Default::default(),
        &workshop,
        'T',
        Dir::West,
        Dir::East,
        9,
    )
    .unwrap();

    (p1, ())
}

fn shortest_path(
    cache: &mut HashMap<(usize, char, Dir, Dir), Option<usize>>,
    workshop: &Workshop,
    room: char,
    side_a: Dir,
    side_b: Dir,
    depth: usize,
) -> Option<usize> {
    if let Some(value) = cache.get(&(depth, room, side_a, side_b)).copied() {
        return value;
    }

    if depth == 0 {
        let start = side_a.to_point(workshop.width, workshop.height);
        let goal = side_b.to_point(workshop.width, workshop.height);
        let dist = bfs(workshop.concretes.get(&room).unwrap(), start, goal);

        cache.insert((depth, room, side_a, side_b), dist);

        return dist;
    }

    let grid = workshop.templates.get(&room).unwrap();
    let value = grid
        .iter()
        .filter(|&(&p, _)| Some(side_a) == Dir::from_point(p, workshop.width, workshop.height))
        .filter_map(|(&start, &room)| {
            let distances = HashMap::from([(start, 0)]);
            let mut prev = HashMap::new();
            let mut queue = BinaryHeap::from_iter([(Reverse(0), start, room, side_a)]);

            while let Some((Reverse(cur_dist), cur_pos, cur_room, cur_from)) = queue.pop() {
                if distances
                    .get(&cur_pos)
                    .is_some_and(|&old_dist| cur_dist > old_dist)
                {
                    continue;
                }

                for direction in Dir::all() {
                    if direction == cur_from {
                        continue;
                    }
                    let Some(dist) =
                        shortest_path(cache, workshop, cur_room, cur_from, direction, depth - 1)
                    else {
                        continue;
                    };

                    let new_dist = cur_dist + dist;
                    if direction == side_b
                        && Some(direction)
                            == Dir::from_point(cur_pos, workshop.width, workshop.height)
                    {
                        return Some(new_dist);
                    }

                    let nb_pos = cur_pos + direction;
                    let Some(&nb) = grid.get(&nb_pos) else {
                        continue;
                    };

                    if distances
                        .get(&nb_pos)
                        .is_none_or(|&old_dist| old_dist > new_dist)
                    {
                        queue.push((Reverse(new_dist + 1), nb_pos, nb, direction.invert()));
                        prev.insert(nb_pos, cur_pos);
                    }
                }
            }

            None
        })
        .min();

    cache.insert((depth, room, side_a, side_b), value);

    value
}

fn bfs(grid: &GridConcrete, start: Point, goal: Point) -> Option<usize> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut visited = HashSet::from([start]);
    while let Some((p, dist)) = queue.pop_front() {
        if p == goal {
            return Some(dist);
        }

        for nb in Dir::all().map(|dir| p + dir) {
            if let Some(&value) = grid.get(&nb)
                && value
                && visited.insert(nb)
            {
                queue.push_back((nb, dist + 1));
            }
        }
    }

    None
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Ord, PartialOrd)]
enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    fn all() -> [Self; 4] {
        [Self::North, Self::East, Self::South, Self::West]
    }

    fn invert(self) -> Self {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }

    fn from_point((r, c): Point, width: i64, height: i64) -> Option<Dir> {
        match (r, c) {
            (0, _) => Some(Dir::North),
            (_, 0) => Some(Dir::West),
            (_, _) if r == height - 1 => Some(Dir::South),
            (_, _) if c == width - 1 => Some(Dir::East),
            _ => None,
        }
    }

    fn to_point(self, width: i64, height: i64) -> Point {
        match self {
            Dir::North => (0, width / 2),
            Dir::East => (height / 2, width - 1),
            Dir::South => (height - 1, width / 2),
            Dir::West => (height / 2, 0),
        }
    }
}

impl Add<Dir> for Point {
    type Output = Point;

    fn add(self, rhs: Dir) -> Self::Output {
        match rhs {
            Dir::North => (self.0 - 1, self.1),
            Dir::East => (self.0, self.1 + 1),
            Dir::South => (self.0 + 1, self.1),
            Dir::West => (self.0, self.1 - 1),
        }
    }
}

const EX: &str = include_str!("inputs/d12.ex");
const IN: &str = include_str!("inputs/d12.in");
