// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Validity ranges shared by schedule versions and product-map versions.
//!
//! A version applies from its `valid_from` up to, but not including, the day
//! after its explicit `valid_to`, or else up to the next version's
//! `valid_from`. The last version without a `valid_to` is open-ended.

use chrono::{Days, NaiveDate};

/// Why a set of versions does not form a valid sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeProblem {
    /// Two versions share a `valid_from`.
    Duplicate(NaiveDate),
    /// A version's `valid_to` is before its `valid_from`.
    Inverted(NaiveDate),
    /// A version's explicit `valid_to` runs past the next version's start.
    Overlap(NaiveDate, NaiveDate),
}

/// Given `(valid_from, valid_to)` pairs sorted by `valid_from`, return each
/// version's exclusive end date, or `None` when it is open-ended.
pub fn effective_ends(
    ranges: &[(NaiveDate, Option<NaiveDate>)],
) -> Result<Vec<Option<NaiveDate>>, RangeProblem> {
    let mut ends = Vec::with_capacity(ranges.len());
    for (i, &(valid_from, valid_to)) in ranges.iter().enumerate() {
        if i > 0 && ranges[i - 1].0 == valid_from {
            return Err(RangeProblem::Duplicate(valid_from));
        }
        if valid_to.is_some_and(|to| to < valid_from) {
            return Err(RangeProblem::Inverted(valid_from));
        }
        let next = ranges.get(i + 1).map(|r| r.0);
        let explicit_end = valid_to.and_then(|d| d.checked_add_days(Days::new(1)));
        if let (Some(end), Some(next)) = (explicit_end, next) {
            if end > next {
                return Err(RangeProblem::Overlap(valid_from, next));
            }
        }
        ends.push(explicit_end.or(next));
    }
    Ok(ends)
}

/// Whether `date` falls in the half-open range `[start, end)`.
pub fn covers(start: NaiveDate, end: Option<NaiveDate>, date: NaiveDate) -> bool {
    start <= date && end.is_none_or(|e| date < e)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn next_start_ends_an_open_version() {
        let ends = effective_ends(&[(d("2020-01-01"), None), (d("2021-01-01"), None)]).unwrap();
        assert_eq!(ends, vec![Some(d("2021-01-01")), None]);
    }

    #[test]
    fn explicit_valid_to_is_inclusive() {
        let ends = effective_ends(&[(d("2020-01-01"), Some(d("2020-06-30")))]).unwrap();
        assert_eq!(ends, vec![Some(d("2020-07-01"))]);
        assert!(covers(d("2020-01-01"), ends[0], d("2020-06-30")));
        assert!(!covers(d("2020-01-01"), ends[0], d("2020-07-01")));
    }

    #[test]
    fn rejects_duplicates_inversions_and_overlaps() {
        assert_eq!(
            effective_ends(&[(d("2020-01-01"), None), (d("2020-01-01"), None)]),
            Err(RangeProblem::Duplicate(d("2020-01-01")))
        );
        assert_eq!(
            effective_ends(&[(d("2020-01-01"), Some(d("2019-12-31")))]),
            Err(RangeProblem::Inverted(d("2020-01-01")))
        );
        assert_eq!(
            effective_ends(&[
                (d("2020-01-01"), Some(d("2021-01-01"))),
                (d("2021-01-01"), None)
            ]),
            Err(RangeProblem::Overlap(d("2020-01-01"), d("2021-01-01")))
        );
    }
}
