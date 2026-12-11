use std::f64::{self, consts::PI};
use super::Problem;

pub struct ChocolateCoveredCandyProblem;

/// Composite Simpson's rule on [lo, hi] with `n` (even) subintervals.
fn simpson<F: Fn(f64) -> f64>(f: F, lo: f64, hi: f64, n: usize) -> f64 {
    let h = (hi - lo) / n as f64;
    let mut sum = f(lo) + f(hi);
    for i in 1..n {
        let w = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += w * f(lo + i as f64 * h);
    }
    sum * h / 3.0
}

impl Problem for ChocolateCoveredCandyProblem {
    fn name(&self) -> String {
        String::from("Chocolate Covered Candy")
    }

    fn number(&self) -> u16 {
        449
    }

    fn solve(&self) -> String {
        /// Volume of a uniform coat of thickness `t` around the spheroid
        /// b^2 (x^2 + y^2) + a^2 z^2 = a^2 b^2
        /// (a = equatorial semi-axis, b = polar semi-axis along z).

        /// Shell = t*S + t^2*M + (4*pi/3)*t^3, where S is the surface area and
        /// M the integral of mean curvature over the surface.
        /// Solved with AI: https://claude.ai/chat/610f0e7d-b560-4c5c-b750-f6d4915cb80e

        let a: f64 = 3.0;
        let b: f64 = 1.0;
        let t: f64 = 1.0;

        let (e, c) = (a, b); // equatorial, polar
        let s2 = |u: f64| c * c - (c * c - e * e) * u * u;

        // Integrands are even in u, so integrate over [0, 1] and double.
        let n = 20_000;
        let s = 2.0 * PI * e * 2.0 * simpson(|u| s2(u).sqrt(), 0.0, 1.0, n);
        let m = PI * c * 2.0 * simpson(|u| 1.0 + e * e / s2(u), 0.0, 1.0, n);

        let volume = t * s + t * t * m + 4.0 * PI * t.powi(3) / 3.0;

        format!("{:.8}", volume)
    }
}