pub fn fixed_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> FRACBITS) as i32
}

pub fn fixed_div(a: i32, b: i32) -> i32 {
    if (a.saturating_abs() >> 14) >= b.saturating_abs() {
        if (a ^ b) < 0 { i32::MIN } else { i32::MAX }
    } else {
        fixed_div2(a, b)
    }
}

const FRACUNIT: f64 = 65536.0;

pub fn fixed_div2(a: i32, b: i32) -> Option<i32> {
    let c = (a as f64) / (b as f64) * FRACUNIT;
    if c >= (i32::MAX as f64 + 1.0) || c < (i32::MIN as f64) {
        return None;
    }
    Some(c as i32)
}
