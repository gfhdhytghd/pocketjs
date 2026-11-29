//! Corner geometry shared by painting, precise hits and the CPU clip reference.
//! Continuous uses a quartic superellipse, not Apple's private curve.

#[inline]
pub(crate) fn unit_contains(x: f32, y: f32, curve: u32) -> bool {
    let xx = x * x;
    let yy = y * y;
    if curve == 1 {
        xx * xx + yy * yy <= 1.0
    } else {
        xx + yy <= 1.0
    }
}

#[inline]
fn sqrt(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1fc0_0000);
    for _ in 0..3 {
        y = 0.5 * (y + x / y);
    }
    y
}

/// Normalized horizontal extent at distance y from a corner's centre.
#[inline]
pub(crate) fn extent(y: f32, curve: u32) -> f32 {
    let y = y.clamp(0.0, 1.0);
    let yy = y * y;
    if curve == 1 {
        sqrt(sqrt((1.0 - yy * yy).max(0.0)))
    } else {
        sqrt((1.0 - yy).max(0.0))
    }
}

pub(crate) fn contains(w: f32, h: f32, radius: f32, curve: u32, x: f32, y: f32) -> bool {
    if x < 0.0 || y < 0.0 || x >= w || y >= h {
        return false;
    }
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.0 {
        return true;
    }
    let dx = (x - x.clamp(r, w - r)) / r;
    let dy = (y - y.clamp(r, h - r)) / r;
    unit_contains(dx, dy, curve)
}
