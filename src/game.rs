use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pos {
    pub x: usize,
    pub y: usize,
}

impl Pos {
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn manhattan(self, other: Self) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }

    pub fn step(self, dir: Dir, width: usize, height: usize) -> Option<Self> {
        match dir {
            Dir::Up => self.y.checked_sub(1).map(|y| Self::new(self.x, y)),
            Dir::Down => (self.y + 1 < height).then_some(Self::new(self.x, self.y + 1)),
            Dir::Left => self.x.checked_sub(1).map(|x| Self::new(x, self.y)),
            Dir::Right => (self.x + 1 < width).then_some(Self::new(self.x + 1, self.y)),
        }
    }

    pub fn dir_to(self, other: Self) -> Option<Dir> {
        if other.x == self.x && other.y + 1 == self.y {
            Some(Dir::Up)
        } else if other.x == self.x && self.y + 1 == other.y {
            Some(Dir::Down)
        } else if other.y == self.y && other.x + 1 == self.x {
            Some(Dir::Left)
        } else if other.y == self.y && self.x + 1 == other.x {
            Some(Dir::Right)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    pub const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    Moved,
    Ate(Pos),
    Won(Pos),
    Died,
}

#[derive(Clone)]
pub struct SnakeGame {
    pub width: usize,
    pub height: usize,
    /// Ordered head (`front`) -> tail (`back`).
    pub body: VecDeque<Pos>,
    /// Previous tick's body for silky-smooth sub-step visual interpolation.
    pub prev_body: VecDeque<Pos>,
    pub dir: Dir,
    pub food: Option<Pos>,
    pub status: Status,
    pub ate_last: bool,
    pub moves: u64,
    pub apples_eaten: usize,
    occupied: Vec<bool>,
    rng: fastrand::Rng,
}

impl SnakeGame {
    pub fn new(width: usize, height: usize, seed: u64) -> Self {
        assert!(width >= 4 && height >= 4, "grid must be at least 4x4");
        assert!(
            width.is_multiple_of(2) || height.is_multiple_of(2),
            "at least one grid dimension must be even for a Hamiltonian cycle"
        );
        let mut occupied = vec![false; width * height];
        // Start along the first 3 cells of the standard Hamiltonian cycle:
        // (0,0) tail -> (1,0) mid -> (2,0) head, facing Right (valid for both even-H and even-W).
        let start = if height.is_multiple_of(2) {
            [Pos::new(2, 0), Pos::new(1, 0), Pos::new(0, 0)]
        } else {
            [Pos::new(0, 2), Pos::new(0, 1), Pos::new(0, 0)]
        };
        let dir = if height.is_multiple_of(2) {
            Dir::Right
        } else {
            Dir::Down
        };
        let mut body = VecDeque::with_capacity(width * height);
        for p in start {
            body.push_back(p);
            occupied[p.y * width + p.x] = true;
        }
        let prev_body = body.clone();
        let mut game = Self {
            width,
            height,
            body,
            prev_body,
            dir,
            food: None,
            status: Status::Playing,
            ate_last: false,
            moves: 0,
            apples_eaten: 0,
            occupied,
            rng: fastrand::Rng::with_seed(seed),
        };
        game.spawn_food();
        game
    }

    #[inline]
    pub fn total_cells(&self) -> usize {
        self.width * self.height
    }

    #[inline]
    pub fn head(&self) -> Pos {
        *self.body.front().expect("snake has head")
    }

    #[inline]
    pub fn tail(&self) -> Pos {
        *self.body.back().expect("snake has tail")
    }

    #[inline]
    pub fn is_occupied(&self, p: Pos) -> bool {
        self.occupied[p.y * self.width + p.x]
    }

    pub fn fill_ratio(&self) -> f32 {
        self.body.len() as f32 / self.total_cells() as f32
    }

    fn spawn_food(&mut self) {
        let empty = self.total_cells().saturating_sub(self.body.len());
        if empty == 0 {
            self.food = None;
            return;
        }
        let target = self.rng.usize(..empty);
        let mut seen = 0;
        for (idx, &occ) in self.occupied.iter().enumerate() {
            if !occ {
                if seen == target {
                    self.food = Some(Pos::new(idx % self.width, idx / self.width));
                    return;
                }
                seen += 1;
            }
        }
        self.food = None;
    }

    pub fn step(&mut self, requested: Dir) -> StepOutcome {
        if self.status != Status::Playing {
            return match self.status {
                Status::Won => StepOutcome::Moved,
                Status::Lost => StepOutcome::Died,
                Status::Playing => unreachable!(),
            };
        }
        let dir = if requested == self.dir.opposite() && self.body.len() > 1 {
            self.dir
        } else {
            requested
        };
        let Some(next) = self.head().step(dir, self.width, self.height) else {
            self.status = Status::Lost;
            return StepOutcome::Died;
        };

        let eating = self.food == Some(next);
        let tail = self.tail();
        // Tail cell vacates simultaneously unless the snake grows this tick.
        if self.is_occupied(next) && (eating || next != tail) {
            self.status = Status::Lost;
            return StepOutcome::Died;
        }

        self.prev_body.clone_from(&self.body);
        self.dir = dir;
        self.moves += 1;
        self.ate_last = eating;

        if !eating {
            let old_tail = self.body.pop_back().expect("tail");
            self.occupied[old_tail.y * self.width + old_tail.x] = false;
        }
        self.body.push_front(next);
        self.occupied[next.y * self.width + next.x] = true;

        if eating {
            self.apples_eaten += 1;
            if self.body.len() == self.total_cells() {
                self.food = None;
                self.status = Status::Won;
                return StepOutcome::Won(next);
            }
            self.spawn_food();
            StepOutcome::Ate(next)
        } else {
            StepOutcome::Moved
        }
    }
}
