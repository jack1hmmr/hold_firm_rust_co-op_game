fn main() {
    // World dimensions
    let width: usize = 29000;
    let height: usize = 29000;

    // Create world grid
    let mut world: Vec<Vec<Cell>> = vec![
        vec![Cell::default(); width];
        height
    ];
}

#[derive(Clone)]
struct Cell {
    elevation: f32,
    slope: f32,

    terrain_type: TerrainType,
    biome: Biome,

    temperature: f32,
    moisture: f32,

    water_depth: f32,
    river_flow: f32,
}

#[derive(Clone, Copy)]
enum TerrainType {
    Plains,
    Hills,
    Mountains,
    Lake,
    River,
}

#[derive(Clone, Copy)]
enum Biome {
    Grassland,
    Forest,
    DenseForest,
    Snow,
}

impl Default for TerrainType {
    fn default() -> Self {
        Self::Plains
    }
}

impl Default for Biome {
    fn default() -> Self {
        Self::Grassland
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            elevation: 0.0,
            slope: 0.0,

            terrain_type: TerrainType::default(),
            biome: Biome::default(),

            temperature: 0.0,
            moisture: 0.0,

            water_depth: 0.0,
            river_flow: 0.0,
        }
    }
}

fn fade(t: f32) -> f32 {
    6.0 * t.powi(5)
        - 15.0 * t.powi(4)
        + 10.0 * t.powi(3)
}

fn hash_grid(x: i64, y: i64, seed: u64) -> u64 {
    let mut h = seed;

    h ^= (x as u64).wrapping_mul(0x9E3779B185EBCA87);
    h = h.rotate_left(27).wrapping_mul(0xC2B2AE3D27D4EB4F);

    h ^= (y as u64).wrapping_mul(0x165667B19E3779F9);

    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51AFD7ED558CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CEB9FE1A85EC53);
    h ^= h >> 33;

    h
}

fn gradient_dot(
    ix: i64,
    iy: i64,
    dx: f32,
    dy: f32,
    seed: u64,
) -> f32 {
    let gradients: [(f32, f32); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.7071, 0.7071),
        (-0.7071, 0.7071),
        (0.7071, -0.7071),
        (-0.7071, -0.7071),
    ];

    let index = (hash_grid(ix, iy, seed) % 8) as usize;

    let (gx, gy) = gradients[index];

    gx * dx + gy * dy
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn noise(x: f32, y: f32, seed: u64) -> f32 {
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;

    let fx = x - x0 as f32;
    let fy = y - y0 as f32;

    let n00 = gradient_dot(x0,     y0,     fx,       fy,       seed);
    let n10 = gradient_dot(x0 + 1, y0,     fx - 1.0, fy,       seed);
    let n01 = gradient_dot(x0,     y0 + 1, fx,       fy - 1.0, seed);
    let n11 = gradient_dot(x0 + 1, y0 + 1, fx - 1.0, fy - 1.0, seed);

    let u = fade(fx);
    let v = fade(fy);

    let nx0 = lerp(n00, n10, u);
    let nx1 = lerp(n01, n11, u);

    lerp(nx0, nx1, v)
}

fn continental(x: f32, y: f32, seed: u64) -> f32 {
    500.0 * noise(x / 16000.0, y / 16000.0, seed)
}

fn regional(x: f32, y: f32, seed: u64) -> f32 {
    200.0 * noise(x / 5000.0, y / 5000.0, seed)
}

fn structural(x: f32, y: f32, seed: u64) -> f32 {
    75.0 * noise(x / 1500.0, y / 1500.0, seed)
}

fn local(x: f32, y: f32, seed: u64) -> f32 {
    20.0 * noise(x / 300.0, y / 300.0, seed)
}

fn detail(x: f32, y: f32, seed: u64) -> f32 {
    4.0 * noise(x / 50.0, y / 50.0, seed)
}

fn mountain_boundary(x: f32, y: f32, seed: u64) -> f32 {
    let width = 29000.0;
    let height = 29000.0;

    let distance = x
        .min(y)
        .min(width - x)
        .min(height - y);

    let influence = 1.0 - (distance / 6000.0).clamp(0.0, 1.0);

    let mountain_noise = noise(x / 1200.0, y / 1200.0, seed);

    influence * (300.0 + mountain_noise * 150.0)
}

fn elevation(x: f32, y: f32, seed: u64) -> f32 {
    continental(x, y, seed)
        + regional(x, y, seed)
        + structural(x, y, seed)
        + local(x, y, seed)
        + detail(x, y, seed)
        + mountain_boundary(x, y, seed)
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CompactCell {
    pub elevation_q: u16,     // Quantized elevation
    pub water_depth_q: u16,   // Quantized water depth (0 = dry)
    pub slope_q: u8,          // Quantized slope/tilt
    pub river_flow_q: u8,     // Quantized river flow
    pub terrain_type: u8,     // TerrainType as u8
    pub biome_and_orient: u8, // bits 0..=3: biome, bits 4..=7: orientation
}

const _: () = assert!(std::mem::size_of::<CompactCell>() == 8);
