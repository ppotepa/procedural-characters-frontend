//! Deterministic sprite sheet layout and transparent RGBA PNG output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
    pub time: f64,
    pub duration: f64,
}

pub struct AtlasPlan {
    duration: f64,
    size: usize,
    columns: usize,
    rows: usize,
    interval: f64,
    fps: f64,
    cells: Vec<Cell>,
}

impl AtlasPlan {
    pub fn new(duration: f64, size: usize, frames: usize, fps: u32) -> Result<Self, &'static str> {
        if !duration.is_finite() || duration <= 0.0 || !(16..=512).contains(&size) || fps > 60 {
            return Err("invalid duration, resolution or FPS");
        }
        let count = if fps == 0 {
            frames
        } else {
            (duration * f64::from(fps) / 1000.0).ceil() as usize
        };
        if !(1..=1200).contains(&count) {
            return Err("invalid frame count");
        }
        let columns = (count as f64).sqrt().ceil() as usize;
        let rows = count.div_ceil(columns);
        if columns * size > 4096 {
            return Err("atlas exceeds 4096 pixels");
        }
        let interval = if fps == 0 {
            duration / count as f64
        } else {
            1000.0 / f64::from(fps)
        };
        let fps = if fps == 0 {
            count as f64 * 1000.0 / duration
        } else {
            f64::from(fps)
        };
        let cells = (0..count)
            .map(|i| {
                let time = i as f64 * interval;
                Cell {
                    x: i % columns * size,
                    y: i / columns * size,
                    time,
                    duration: interval.min(duration - time),
                }
            })
            .collect();
        Ok(Self {
            duration,
            size,
            columns,
            rows,
            interval,
            fps,
            cells,
        })
    }

    pub fn duration(&self) -> f64 {
        self.duration
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn columns(&self) -> usize {
        self.columns
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn interval(&self) -> f64 {
        self.interval
    }
    pub fn fps(&self) -> f64 {
        self.fps
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Sample at absolute times. Unused atlas cells are transparent.
    pub fn bake<E>(
        &self,
        mut sample: impl FnMut(f64, f64, &mut [u8]) -> Result<(), E>,
    ) -> Result<Atlas, E> {
        let width = self.columns * self.size;
        let height = self.rows * self.size;
        let mut rgba = vec![0; width * height * 4];
        let stride = self.size * 4;
        let mut tile = vec![0; stride * self.size];
        for cell in &self.cells {
            tile.fill(0);
            sample(cell.time, self.interval, &mut tile)?;
            for (row, data) in tile.chunks_exact(stride).enumerate() {
                let offset = ((cell.y + row) * width + cell.x) * 4;
                rgba[offset..offset + stride].copy_from_slice(data);
            }
        }
        Ok(Atlas {
            width,
            height,
            rgba,
        })
    }
}

pub struct Atlas {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Atlas {
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Write RFC 1950 stored blocks to avoid a compression dependency.
    pub fn png(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity((self.width * 4 + 1) * self.height);
        for row in self.rgba.chunks_exact(self.width * 4) {
            raw.push(0);
            raw.extend_from_slice(row);
        }
        let mut zlib = vec![0x78, 0x01];
        for (i, block) in raw.chunks(65535).enumerate() {
            let len = block.len() as u16;
            zlib.push(u8::from((i + 1) * 65535 >= raw.len()));
            zlib.extend_from_slice(&len.to_le_bytes());
            zlib.extend_from_slice(&(!len).to_le_bytes());
            zlib.extend_from_slice(block);
        }
        let (a, b) = raw.into_iter().fold((1_u32, 0_u32), |(a, b), value| {
            let a = (a + u32::from(value)) % 65521;
            (a, (b + a) % 65521)
        });
        zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut header = Vec::with_capacity(13);
        header.extend_from_slice(&(self.width as u32).to_be_bytes());
        header.extend_from_slice(&(self.height as u32).to_be_bytes());
        header.extend_from_slice(&[8, 6, 0, 0, 0]);
        chunk(&mut png, b"IHDR", &header);
        chunk(&mut png, b"IDAT", &zlib);
        chunk(&mut png, b"IEND", &[]);
        png
    }
}

fn chunk(png: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    png.extend_from_slice(name);
    png.extend_from_slice(data);
    let mut crc = u32::MAX;
    for &byte in name.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0_u32.wrapping_sub(crc & 1));
        }
    }
    png.extend_from_slice(&(!crc).to_be_bytes());
}

#[test]
fn atlas_retains_nominal_interval_and_transparent_unused_cell() {
    let plan = AtlasPlan::new(251.0, 16, 0, 8).unwrap();
    assert_eq!(
        plan.cells(),
        &[
            Cell {
                x: 0,
                y: 0,
                time: 0.0,
                duration: 125.0
            },
            Cell {
                x: 16,
                y: 0,
                time: 125.0,
                duration: 125.0
            },
            Cell {
                x: 0,
                y: 16,
                time: 250.0,
                duration: 1.0
            },
        ]
    );
    let atlas = plan
        .bake(|time, interval, tile| {
            assert_eq!(interval, 125.0);
            tile.fill(time as u8 + 1);
            Ok::<(), ()>(())
        })
        .unwrap();
    assert_eq!((atlas.width(), atlas.height()), (32, 32));
    assert_eq!(atlas.rgba()[(16 * 32 + 16) * 4], 0);
    assert_eq!(atlas.rgba()[(16 * 32) * 4], 251);
    assert_eq!(&atlas.png()[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn plans_match_javascript_at_fractional_rates_and_limits() {
    let mut cells = Vec::new().into_iter();
    for line in include_str!("../../fixtures/atlas.tsv").lines() {
        let mut fields = line.split(char::from(9));
        let kind = fields.next().unwrap();
        let data: Vec<_> = fields.map(|s| s.parse::<f64>().unwrap()).collect();
        if kind == "cell" {
            let cell = cells.next().unwrap();
            assert_eq!(
                cell,
                Cell {
                    x: data[0] as usize,
                    y: data[1] as usize,
                    time: data[2],
                    duration: data[3]
                }
            );
        } else {
            assert!(cells.next().is_none());
            let plan = AtlasPlan::new(data[0], data[1] as usize, data[2] as usize, data[3] as u32);
            if kind == "invalid" {
                assert!(plan.is_err());
                continue;
            }
            let plan = plan.unwrap();
            assert_eq!(
                [
                    plan.columns() as f64,
                    plan.rows() as f64,
                    plan.interval(),
                    plan.fps(),
                    plan.cells().len() as f64
                ],
                data[4..]
            );
            cells = plan.cells.into_iter();
        }
    }
    assert!(cells.next().is_none());
}
