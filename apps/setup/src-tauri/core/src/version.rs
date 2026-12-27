//! Compares versions such as `1.4.0` and `1.4.0-beta.2`.
use std::cmp::Ordering;

pub fn compare(a: &str, b: &str) -> Ordering {
    let split = |v: &str| -> (Vec<u64>, Option<String>) {
        let v = v.trim().trim_start_matches('v');
        let v = v.split('+').next().unwrap_or(v);
        let (core, pre) = v.split_once('-').map_or((v, None), |(c, p)| (c, Some(p.to_string())));
        (core.split('.').map(|n| n.parse().unwrap_or(0)).collect(), pre)
    };
    let ((ca, pa), (cb, pb)) = (split(a), split(b));
    for i in 0..ca.len().max(cb.len()) {
        let order = ca.get(i).unwrap_or(&0).cmp(cb.get(i).unwrap_or(&0));
        if order.is_ne() { return order; }
    }
    match (pa, pb) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => compare_pre(&a, &b),
    }
}

fn compare_pre(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.split('.'), b.split('.'));
    loop {
        let order = match (a.next(), b.next()) {
            (None, None) => return Ordering::Equal,
            (None, _) => Ordering::Less,
            (_, None) => Ordering::Greater,
            (Some(x), Some(y)) => match (x.parse::<u64>(), y.parse::<u64>()) {
                (Ok(x), Ok(y)) => x.cmp(&y),
                (Ok(_), _) => Ordering::Less,
                (_, Ok(_)) => Ordering::Greater,
                _ => x.cmp(y),
            },
        };
        if order.is_ne() { return order; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orders_versions() {
        for (low, high) in [("0.1.0", "0.2.0"), ("0.9.0", "0.10.0"), ("1.0.0-beta.2", "1.0.0-beta.10"), ("1.0.0-rc.1", "1.0.0"), ("1.0", "1.0.1")] {
            assert_eq!(compare(low, high), Ordering::Less, "{low} < {high}");
            assert_eq!(compare(high, low), Ordering::Greater);
        }
        assert_eq!(compare("v1.2.0", "1.2"), Ordering::Equal);
    }
}
