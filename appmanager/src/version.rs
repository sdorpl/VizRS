//! Wersje pakietu: rok.miesiąc.rewizja (`26.11.16`), wydanie wstępne z łącznikiem (`26.12.1-rc1`) jest starsze
//! od wydania bez łącznika o tym samym numerze.

use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    nums: Vec<u64>,
    pre: Option<String>,
    text: String,
}

impl Version {
    /// `v26.11.16`, `26.11.16`, `26.12.1-rc1`; inne – `None`. Debianowe `26.11.16-1` (rewizja paczki) też przechodzi.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        if s.is_empty() || s.len() > 40 {
            return None;
        }
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (s, None),
        };
        let nums: Option<Vec<u64>> = core.split('.').map(|p| p.parse().ok()).collect();
        let nums = nums.filter(|n| !n.is_empty() && n.len() <= 4)?;
        if pre
            .as_deref()
            .is_some_and(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'))
        {
            return None;
        }
        Some(Version {
            nums,
            pre,
            text: s.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        let n = self.nums.len().max(o.nums.len());
        for i in 0..n {
            let (a, b) = (
                self.nums.get(i).copied().unwrap_or(0),
                o.nums.get(i).copied().unwrap_or(0),
            );
            if a != b {
                return a.cmp(&b);
            }
        }
        match (&self.pre, &o.pre) {
            (None, None) => Ordering::Equal,
            // „26.11.16-1” z dpkg to rewizja paczki, nie wydanie wstępne – porównujemy tylko liczby
            (Some(p), None) | (None, Some(p)) if p.chars().all(|c| c.is_ascii_digit()) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn order() {
        assert!(v("26.11.16") > v("26.11.9"));
        assert!(v("v26.12.1") > v("26.11.40"));
        assert!(v("26.12.1-rc1") < v("26.12.1"));
        assert_eq!(v("26.11.16-1").cmp(&v("26.11.16")), Ordering::Equal);
        assert!(v("2.0.20") < v("26.11.1"));
    }

    #[test]
    fn rejects_garbage() {
        for s in [
            "",
            "v",
            "abc",
            "26..1",
            "26.11.x",
            "1.2.3.4.5",
            "26.11.1-",
            "26.11.1-a b",
        ] {
            assert!(Version::parse(s).is_none(), "{s}");
        }
    }
}
