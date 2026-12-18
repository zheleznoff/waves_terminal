use std::f32::consts::TAU;

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn hash2(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x27d4_eb2d) ^ y.wrapping_mul(0x1656_67b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn grad_dot(ix: i32, iy: i32, dx: f32, dy: f32) -> f32 {
    let angle = hash2(ix as u32, iy as u32) * TAU;
    dx * angle.cos() + dy * angle.sin()
}

#[inline]
pub fn grad_noise2(x: f32, y: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;

    let u = fade(xf);
    let v = fade(yf);

    let n00 = grad_dot(xi, yi, xf, yf);
    let n10 = grad_dot(xi + 1, yi, xf - 1.0, yf);
    let n01 = grad_dot(xi, yi + 1, xf, yf - 1.0);
    let n11 = grad_dot(xi + 1, yi + 1, xf - 1.0, yf - 1.0);

    let nx0 = n00 + (n10 - n00) * u;
    let nx1 = n01 + (n11 - n01) * u;
    (0.5 + 0.7 * (nx0 + (nx1 - nx0) * v)).clamp(0.0, 1.0)
}

#[inline]
pub fn fbm2(x: f32, y: f32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.55;
    let mut norm = 0.0;
    let mut px = x;
    let mut py = y;

    for _ in 0..3 {
        sum += grad_noise2(px, py) * amp;
        norm += amp;
        let rx = 1.6 * px + 1.2 * py;
        let ry = -1.2 * px + 1.6 * py;
        px = rx;
        py = ry;
        amp *= 0.48;
    }

    sum / norm
}

#[inline]
pub fn sea_octave(x: f32, y: f32, choppy: f32) -> f32 {
    let n = (grad_noise2(x, y) - 0.5) * 2.0;
    let ux = x + n;
    let uy = y + n;

    let mut wvx = 1.0 - ux.sin().abs();
    let mut wvy = 1.0 - uy.sin().abs();
    let swvx = ux.cos().abs();
    let swvy = uy.cos().abs();

    wvx += (swvx - wvx) * wvx;
    wvy += (swvy - wvy) * wvy;

    let prod = (wvx * wvy).max(0.0);
    (1.0 - prod.powf(0.65)).max(0.0).powf(choppy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoothstep_is_bounded_and_monotonic() {
        assert_eq!(smoothstep(0.2, 0.8, 0.0), 0.0);
        assert_eq!(smoothstep(0.2, 0.8, 1.0), 1.0);
        let mid = smoothstep(0.2, 0.8, 0.5);
        assert!((mid - 0.5).abs() < 1e-6);
    }

    #[test]
    fn fbm_and_sea_octave_stay_in_unit_range() {
        for i in 0..50 {
            let x = i as f32 * 0.37;
            let y = i as f32 * -0.23;
            let v = fbm2(x, y);
            let s = sea_octave(x, y, 2.2);
            assert!((0.0..=1.0).contains(&v));
            assert!((0.0..=1.0).contains(&s));
        }
    }
}
