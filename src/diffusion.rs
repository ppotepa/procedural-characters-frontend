use crate::Dither;

pub(crate) struct Diffusion {
    rows: [Vec<f32>; 3],
    atkinson: bool,
    weight: f64,
}

impl Diffusion {
    pub fn new(width: usize, strength: f64, dither: Dither) -> Option<Self> {
        if strength == 0.0 {
            return None;
        }
        let (atkinson, weight) = match dither {
            Dither::Atkinson => (true, strength / 8.0),
            Dither::Floyd => (false, strength / 16.0),
            _ => return None,
        };
        let row = (width + 3) * 3;
        Some(Self {
            rows: [
                vec![0.0; row],
                vec![0.0; row],
                if atkinson { vec![0.0; row] } else { Vec::new() },
            ],
            atkinson,
            weight,
        })
    }

    pub fn error(&self, x: usize, channel: usize) -> f64 {
        f64::from(self.rows[0][(x + 1) * 3 + channel])
    }

    pub fn spread(&mut self, x: usize, errors: [f64; 3], protect: f64, across: bool, below: bool) {
        let [row, next, far] = &mut self.rows;
        let add = |value: &mut f32, error: f64| *value = (f64::from(*value) + error) as f32;
        for (c, error) in errors.into_iter().enumerate() {
            let j = (x + 1) * 3 + c;
            let error = error * (self.weight * protect);
            if self.atkinson {
                add(&mut row[j + 3], error);
                if across {
                    add(&mut row[j + 6], error);
                }
                add(&mut next[j - 3], error);
                add(&mut next[j], error);
                add(&mut next[j + 3], error);
                if below {
                    add(&mut far[j], error);
                }
            } else {
                add(&mut row[j + 3], 7.0 * error);
                add(&mut next[j - 3], 3.0 * error);
                add(&mut next[j], 5.0 * error);
                add(&mut next[j + 3], error);
            }
        }
    }

    pub fn advance(&mut self) {
        if self.atkinson {
            self.rows.rotate_left(1);
            self.rows[2].fill(0.0);
        } else {
            self.rows.swap(0, 1);
            self.rows[1].fill(0.0);
        }
    }
}
