//! How a window travels to its app cell on the bar, and back out of it.
//!
//! Only numbers live here: where the moving picture is at a given moment of the flight. The shell paints
//! and moves the real visual, and re-reads the target every tick, so a bar that is rearranged in the
//! middle of a flight leads it to the icon's new place instead of the old one.
use crate::{rect, Rect};

/// The whole flight, in milliseconds at the normal speed.
pub const FLIGHT_MS: f32 = 420.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Into the app's icon on the bar: the picture shrinks and fades as it arrives.
    ToIcon,
    /// Out of the icon to the window's place: the picture grows and fades in at the start.
    FromIcon,
}

/// Where the flight begins and where it goes, in pixels of the desktop. `to` is re-read every tick:
/// the caller hands in the icon as it stands at that moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from: Rect,
    pub to: Rect,
    pub dir: Dir,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Flight {
    /// The picture at progress `t`, 0 at the start and 1 at the end: its rectangle and its opacity.
    /// The centre travels on a straight line between the two centres; the size follows the same
    /// progress, so nothing passes through the middle of the screen unless that is where it ends.
    pub fn at(&self, t: f32) -> (Rect, f32) {
        let t = t.clamp(0.0, 1.0);
        let p = smooth(t);
        let (a, b) = (self.from, self.to);
        // A small arc across the way: the picture swings a little towards the top of the screen, never
        // more than a fraction of the distance. The bend is the same whichever way the flight goes, so
        // the way back is the way in played backwards.
        let (dx, dy) = (b.cx() - a.cx(), b.cy() - a.cy());
        let len = dx.hypot(dy).max(1.0);
        let bow = (len * 0.06).min(48.0) * (1.0 - (2.0 * t - 1.0).powi(2));
        let (mut nx, mut ny) = (-dy / len, dx / len);
        if ny > 0.0 || ny == 0.0 && nx > 0.0 {
            nx = -nx;
            ny = -ny;
        }
        let cx = a.cx() + dx * p + nx * bow;
        let cy = a.cy() + dy * p + ny * bow;
        let w = a.w + (b.w - a.w) * p;
        let h = a.h + (b.h - a.h) * p;
        let opacity = match self.dir {
            // Fades only on the last fifth, when it is already small.
            Dir::ToIcon => {
                if t < 0.8 {
                    1.0
                } else {
                    1.0 - (t - 0.8) / 0.2
                }
            }
            // Appears as it leaves the icon, then stays solid to the end.
            Dir::FromIcon => {
                if t > 0.3 {
                    1.0
                } else {
                    t / 0.3
                }
            }
        };
        (rect(cx - w / 2.0, cy - h / 2.0, w.max(1.0), h.max(1.0)), opacity.clamp(0.0, 1.0))
    }

    /// Where the target sits now, in the same units as `from`: the icon's centre must not be replaced
    /// by the middle of the screen when the icon is gone. The caller checks that an icon exists.
    pub fn retarget(&mut self, to: Rect) {
        self.to = to;
    }

    pub fn done(&self, elapsed_ms: f32) -> bool {
        elapsed_ms >= FLIGHT_MS
    }

    /// How far along, 0..1, after `elapsed_ms`.
    pub fn progress(elapsed_ms: f32) -> f32 {
        if FLIGHT_MS <= 0.0 {
            1.0
        } else {
            (elapsed_ms / FLIGHT_MS).clamp(0.0, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon() -> Rect {
        rect(900.0, 1020.0, 26.0, 26.0)
    }
    fn window() -> Rect {
        rect(300.0, 120.0, 800.0, 520.0)
    }

    #[test]
    fn a_flight_starts_at_the_window_and_ends_in_the_icon() {
        let f = Flight { from: window(), to: icon(), dir: Dir::ToIcon };
        let (start, a0) = f.at(0.0);
        assert_eq!((start.center_point(), a0), (window().center_point(), 1.0));
        let (end, a1) = f.at(1.0);
        assert!((end.cx() - icon().cx()).abs() < 0.001 && (end.cy() - icon().cy()).abs() < 0.001, "{end:?}");
        assert!((end.w - icon().w).abs() < 0.001 && (end.h - icon().h).abs() < 0.001);
        assert!(a1 < 1e-6, "gone by the time it is in the icon: {a1}");
        assert!(f.done(FLIGHT_MS));
        assert!(!f.done(FLIGHT_MS - 1.0));
    }

    #[test]
    fn a_restore_grows_out_of_the_icon_into_the_windows_place() {
        let f = Flight { from: icon(), to: window(), dir: Dir::FromIcon };
        let (start, a0) = f.at(0.0);
        assert!((start.cx() - icon().cx()).abs() < 0.001 && a0 == 0.0);
        let (end, a1) = f.at(1.0);
        assert_eq!((end.center_point(), a1), (window().center_point(), 1.0));
        // The very same pairs, played the other way: no jump at either end.
        let back = Flight { from: window(), to: icon(), dir: Dir::ToIcon };
        for k in 1..10 {
            let t = k as f32 / 10.0;
            let (r, _) = f.at(t);
            let (q, _) = back.at(1.0 - t);
            assert!((r.cx() - q.cx()).abs() < 1.0 && (r.cy() - q.cy()).abs() < 1.0, "{t}: {r:?} vs {q:?}");
        }
    }

    /// It never flies through the centre of the screen as an anchor: on the way the picture is always
    /// between the window and the icon, and inside their bounding box (plus the small arc).
    #[test]
    fn the_way_stays_between_the_window_and_the_icon() {
        let (a, b) = (window(), icon());
        let f = Flight { from: a, to: b, dir: Dir::ToIcon };
        let (x0, x1) = (a.x.min(b.x) - 60.0, a.right().max(b.right()) + 60.0);
        let (y0, y1) = (a.y.min(b.y), a.bottom().max(b.bottom()) + 60.0);
        // A window over the middle is fine; what matters is that it gets smaller the whole way.
        let mut last = f32::INFINITY;
        for k in 0..=20 {
            let (r, o) = f.at(k as f32 / 20.0);
            assert!(r.x >= x0 && r.x <= x1 && r.y >= y0 && r.y <= y1, "{k}: {r:?}");
            assert!(r.w <= last + 0.001, "it only shrinks on the way in: {k}: {}", r.w);
            last = r.w;
            assert!((0.0..=1.0).contains(&o));
        }
    }

    #[test]
    fn a_new_icon_moves_the_target_without_a_jump_at_the_far_end() {
        let mut f = Flight { from: window(), to: icon(), dir: Dir::ToIcon };
        let moved = rect(1200.0, 1020.0, 26.0, 26.0);
        f.retarget(moved);
        let (end, _) = f.at(1.0);
        assert_eq!((end.cx(), end.cy()), (moved.cx(), moved.cy()), "it goes to where the icon is now");
    }

    #[test]
    fn the_progress_runs_once_and_stays_in_range() {
        assert_eq!(Flight::progress(-50.0), 0.0);
        assert_eq!(Flight::progress(0.0), 0.0);
        assert_eq!(Flight::progress(FLIGHT_MS), 1.0);
        assert_eq!(Flight::progress(FLIGHT_MS * 3.0), 1.0);
    }
}
