//! Erin's First Incremental: the rules (`rules.rs`, `mechanics.rs`) and the bot that tests them.
//! The iPhone app talks to them through `app/wasm`. The first version of the screens, in Godot, uses `node.rs`, which is
//! only compiled with the `godot` feature.

pub mod bot;
pub mod mechanics;
#[cfg(feature = "godot")]
mod node;
pub mod rules;

/// Number for display, rounded down.
pub fn format_number(n: f64) -> String {
    format_whole(n, false)
}

/// Whole numbers with commas up to 99,999, then scientific notation with three digits: 1.46e8.
pub fn format_whole(n: f64, round_up: bool) -> String {
    if !n.is_finite() {
        return "Infinity".into();
    }
    let n = n.max(0.0);
    let whole = |v: f64| if round_up { (v - 1e-9).ceil().max(0.0) } else { (v + 1e-9).floor() };
    if whole(n) < 100_000.0 {
        return commas(whole(n) as u64);
    }
    let mut e = n.log10().floor() as i32;
    let digits = |e: i32| {
        let v = n / 10f64.powi(e - 2);
        if round_up { (v - 1e-6).ceil() } else { (v + 1e-6).floor() }
    };
    // log10 can be off by a hair next to a power of ten, and rounding up can carry over.
    if digits(e) >= 1000.0 {
        e += 1;
    } else if digits(e) < 100.0 {
        e -= 1;
    }
    let v = digits(e) as u64;
    format!("{}.{:02}e{e}", v / 100, v % 100)
}

fn commas(v: u64) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers() {
        use super::{format_number as f, format_whole};
        assert_eq!(f(5.0), "5");
        assert_eq!(f(2.5), "2");
        assert_eq!(f(950.0), "950");
        assert_eq!(f(33_840.0), "33,840");
        assert_eq!(f(99_999.9), "99,999");
        assert_eq!(f(100_000.0), "1.00e5");
        assert_eq!(f(146_700_000.0), "1.46e8");
        assert_eq!(f(9.999e20), "9.99e20");
        assert_eq!(format_whole(9.999e20, true), "1.00e21");
        assert_eq!(format_whole(146_700_000.0, true), "1.47e8");
        assert_eq!(f(1e276), "1.00e276");
        assert_eq!(f(2.75e275), "2.75e275");
        assert_eq!(format_whole(5.35, true), "6");
        assert_eq!(format_whole(5.0, true), "5");
        for e in 5..300 {
            assert_eq!(f(10f64.powi(e)), format!("1.00e{e}"));
        }
    }
}
