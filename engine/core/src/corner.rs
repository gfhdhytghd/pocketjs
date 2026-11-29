//! Continuous corners use three cubic Bezier segments, calibrated against
//! native SwiftUI Shape.path output. Radius keeps its half-short-edge meaning;
//! the curved transition can extend farther along a straight edge.

pub(crate) const EXTENT: f32 = 1.5286649;

#[inline]
fn cubic(p: [f32; 4], t: f32) -> f32 {
    let u = 1.0 - t;
    u * u * u * p[0] + 3.0 * u * u * t * p[1] + 3.0 * u * t * t * p[2] + t * t * t * p[3]
}

/// Inset from the left edge at a given row. Radii are the original nominal
/// radius transformed along each axis, not the longer transition extents.
/// The same arithmetic is implemented in the Android clip shader/helper.
pub(crate) fn inset(w: f32, h: f32, rx: f32, ry: f32, y: f32) -> f32 {
    let rx = rx.max(0.0).min(w * 0.5);
    let ry = ry.max(0.0).min(h * 0.5);
    if rx <= 0.0 || ry <= 0.0 {
        return 0.0;
    }
    let ex = (EXTENT * rx).min(w * 0.5);
    let ey = (EXTENT * ry).min(h * 0.5);
    let dy = y.min(h - y).max(0.0);
    if dy >= ey {
        return 0.0;
    }
    if dy <= 0.0 {
        return ex;
    }
    let sx = ex / rx;
    let sy = ey / ry;
    let ax = ((sx - 1.0) / (EXTENT - 1.0)).clamp(0.0, 1.0);
    let ay = ((sy - 1.0) / (EXTENT - 1.0)).clamp(0.0, 1.0);
    let q = dy / ry;
    let (px, py) = if q < 0.0749114 {
        (
            [sx, 0.96 + 0.12849 * ax, 0.82 + 0.048407 * ax, 0.631494],
            [0.0, 0.0, 0.0, 0.0749114],
        )
    } else if q < 0.631494 {
        (
            [0.631494, 0.372824, 0.16906, 0.0749114],
            [0.0749114, 0.16906, 0.372824, 0.631494],
        )
    } else {
        (
            [0.0749114, 0.0, 0.0, 0.0],
            [0.631494, 0.82 + 0.048407 * ay, 0.96 + 0.12849 * ay, sy],
        )
    };
    // Monotonic inversion, fixed iteration count for CPU/GPU agreement.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..16 {
        let t = (lo + hi) * 0.5;
        if cubic(py, t) < q {
            lo = t;
        } else {
            hi = t;
        }
    }
    rx * cubic(px, (lo + hi) * 0.5)
}

pub(crate) fn contains_scaled(w: f32, h: f32, rx: f32, ry: f32, x: f32, y: f32) -> bool {
    if x < 0.0 || y < 0.0 || x >= w || y >= h {
        return false;
    }
    if rx <= 0.0 || ry <= 0.0 {
        return true;
    }
    let dx = x.min(w - x);
    if dx >= (EXTENT * rx).min(w * 0.5) {
        return true;
    }
    dx >= inset(w, h, rx, ry, y)
}

pub(crate) fn contains(w: f32, h: f32, radius: f32, curve: u32, x: f32, y: f32) -> bool {
    if x < 0.0 || y < 0.0 || x >= w || y >= h {
        return false;
    }
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.0 {
        return true;
    }
    if curve == 1 {
        return contains_scaled(w, h, r, r, x, y);
    }
    let dx = (x - x.clamp(r, w - r)) / r;
    let dy = (y - y.clamp(r, h - r)) / r;
    dx * dx + dy * dy <= 1.0
}
