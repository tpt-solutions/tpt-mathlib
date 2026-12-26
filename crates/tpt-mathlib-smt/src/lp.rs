//! Exact LP fallback for Farkas certificate search.
//!
//! The enumerative search in [`crate::prove`] only tries multipliers in
//! `[-MAX_MULTIPLIER, MAX_MULTIPLIER]`. This module finds multipliers of any
//! size by solving a feasibility problem exactly:
//!
//! * `λ_i >= 0` for each `>= 0` row; `λ_i` free for each `== 0` row (split as
//!   `p_i - q_i` with `p_i, q_i >= 0`).
//! * For every variable `v`: `sum_i coeff_i(v) * λ_i = 0`.
//! * `sum_i constant_i * λ_i <= -1`, so the weighted sum is a negative constant.
//!   Or, for a strict row, the constant is zero and the strict multipliers sum
//!   to one, so the weighted sum is strictly positive yet identically zero.
//!
//! Such a `λ` is a Farkas witness. Phase I of the simplex method decides
//! feasibility with Bland's rule (no cycling). Arithmetic is exact rational
//! over `i128`. Any overflow makes the search give up (`None`), which the
//! caller reports as "no certificate". Nothing is trusted: the result is
//! re-checked by [`crate::check_certificate`].

use crate::rows::Row;
use std::cmp::Ordering;

/// Iteration cap as a belt-and-braces guard. Bland's rule terminates, so
/// this is only reached if the arithmetic is badly wrong.
const MAX_PIVOTS: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Q {
    n: i128,
    /// Always positive.
    d: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Q {
    fn new(n: i128, d: i128) -> Option<Q> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d).max(1);
        let (mut n, mut d) = (n / g, d / g);
        if d < 0 {
            n = n.checked_neg()?;
            d = d.checked_neg()?;
        }
        Some(Q { n, d })
    }

    fn int(n: i128) -> Q {
        Q { n, d: 1 }
    }

    fn add(self, o: Q) -> Option<Q> {
        let n = self
            .n
            .checked_mul(o.d)?
            .checked_add(o.n.checked_mul(self.d)?)?;
        Q::new(n, self.d.checked_mul(o.d)?)
    }

    fn sub(self, o: Q) -> Option<Q> {
        self.add(Q {
            n: o.n.checked_neg()?,
            d: o.d,
        })
    }

    fn mul(self, o: Q) -> Option<Q> {
        Q::new(self.n.checked_mul(o.n)?, self.d.checked_mul(o.d)?)
    }

    fn div(self, o: Q) -> Option<Q> {
        if o.n == 0 {
            return None;
        }
        Q::new(self.n.checked_mul(o.d)?, self.d.checked_mul(o.n)?)
    }

    fn cmp_q(self, o: Q) -> Option<Ordering> {
        Some(self.n.checked_mul(o.d)?.cmp(&o.n.checked_mul(self.d)?))
    }

    fn is_zero(self) -> bool {
        self.n == 0
    }
}

/// Which contradiction the witness must show (see [`crate::rows::refutes`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    /// The combination reduces to a constant `c <= -1`.
    Negative,
    /// The combination reduces to `0`, and strict rows have multipliers summing to 1.
    ZeroStrict,
}

/// Find Farkas multipliers for `rows` (premises first, negated goal last), of
/// any magnitude. Returns `None` if no witness exists or the exact arithmetic
/// would overflow `i128`/`i64`.
pub fn find_farkas_multipliers(rows: &[Row]) -> Option<Vec<i64>> {
    solve_farkas(rows, Case::Negative).or_else(|| solve_farkas(rows, Case::ZeroStrict))
}

fn solve_farkas(rows: &[Row], case: Case) -> Option<Vec<i64>> {
    // Column layout: for each row a "positive" column; for each equality row
    // also a "negative" column; then one slack column for the constant bound.
    let mut pos = Vec::with_capacity(rows.len());
    let mut neg: Vec<Option<usize>> = Vec::with_capacity(rows.len());
    let mut ncols = 0usize;
    for row in rows {
        pos.push(ncols);
        ncols += 1;
        if row.is_eq {
            neg.push(Some(ncols));
            ncols += 1;
        } else {
            neg.push(None);
        }
    }
    let slack = ncols;
    ncols += 1;

    // Equations: one per variable, plus the constant bound.
    let mut vars: Vec<&String> = rows.iter().flat_map(|r| r.coeffs.keys()).collect();
    vars.sort();
    vars.dedup();
    let m = vars.len()
        + match case {
            Case::Negative => 1,
            Case::ZeroStrict => 2,
        };

    // Each equation: (coefficients over the real columns, right-hand side).
    let mut eqs: Vec<(Vec<Q>, Q)> = Vec::with_capacity(m);
    for var in &vars {
        let mut eq = vec![Q::int(0); ncols];
        for (i, row) in rows.iter().enumerate() {
            if let Some(c) = row.coeffs.get(*var) {
                eq[pos[i]] = Q::int(*c);
                if let Some(q) = neg[i] {
                    eq[q] = Q::int(-*c);
                }
            }
        }
        eqs.push((eq, Q::int(0)));
    }
    // The constant bound: -sum_i k_i λ_i = rhs.
    let mut bound = vec![Q::int(0); ncols];
    for (i, row) in rows.iter().enumerate() {
        bound[pos[i]] = Q::int(-row.constant);
        if let Some(q) = neg[i] {
            bound[q] = Q::int(row.constant);
        }
    }
    match case {
        Case::Negative => {
            // -sum_i k_i λ_i - s = 1, so the constant is at most -1.
            bound[slack] = Q::int(-1);
            eqs.push((bound, Q::int(1)));
        }
        Case::ZeroStrict => {
            // sum_i k_i λ_i = 0, and the strict multipliers sum to 1.
            eqs.push((bound, Q::int(0)));
            let mut strict_sum = vec![Q::int(0); ncols];
            for (i, row) in rows.iter().enumerate() {
                if row.strict {
                    strict_sum[pos[i]] = Q::int(1);
                }
            }
            eqs.push((strict_sum, Q::int(1)));
        }
    }

    // Make every right-hand side non-negative, then add one artificial column
    // per equation (the initial basis).
    let total = ncols + m;
    let mut t: Vec<Vec<Q>> = Vec::with_capacity(m);
    for (i, (mut coeffs, mut b)) in eqs.into_iter().enumerate() {
        if b.n < 0 {
            for x in coeffs.iter_mut() {
                *x = x.mul(Q::int(-1))?;
            }
            b = b.mul(Q::int(-1))?;
        }
        coeffs.resize(total + 1, Q::int(0));
        coeffs[ncols + i] = Q::int(1);
        coeffs[total] = b;
        t.push(coeffs);
    }
    let mut basis: Vec<usize> = (0..m).map(|i| ncols + i).collect();

    // Phase I: minimise the sum of artificial variables.
    for _ in 0..MAX_PIVOTS {
        // Reduced cost of column j: c_j - sum_i c_{B_i} T[i][j]; c = 1 on artificials.
        let mut entering = None;
        for j in 0..total {
            let mut d = Q::int(if j >= ncols { 1 } else { 0 });
            for (i, row) in t.iter().enumerate() {
                if basis[i] >= ncols {
                    d = d.sub(row[j])?;
                }
            }
            if d.n < 0 {
                entering = Some(j);
                break; // Bland's rule: smallest index.
            }
        }
        let Some(j) = entering else { break };

        // Ratio test, ties broken by smallest basis index (Bland's rule).
        let mut leaving: Option<(usize, Q)> = None;
        for (i, row) in t.iter().enumerate() {
            if row[j].n > 0 {
                let ratio = row[total].div(row[j])?;
                let better = match leaving {
                    None => true,
                    Some((best, best_ratio)) => match ratio.cmp_q(best_ratio)? {
                        Ordering::Less => true,
                        Ordering::Equal => basis[i] < basis[best],
                        Ordering::Greater => false,
                    },
                };
                if better {
                    leaving = Some((i, ratio));
                }
            }
        }
        // Phase I objective is bounded below by 0, so this cannot happen.
        let (r, _) = leaving?;

        // Pivot on (r, j).
        let p = t[r][j];
        for x in t[r].iter_mut() {
            *x = x.div(p)?;
        }
        let pivot_row = t[r].clone();
        for (i, row) in t.iter_mut().enumerate() {
            if i != r && !row[j].is_zero() {
                let f = row[j];
                for (x, pv) in row.iter_mut().zip(&pivot_row) {
                    *x = x.sub(f.mul(*pv)?)?;
                }
            }
        }
        basis[r] = j;
    }

    // Feasible iff every artificial variable is zero.
    let infeasibility = t
        .iter()
        .enumerate()
        .filter(|(i, _)| basis[*i] >= ncols)
        .try_fold(Q::int(0), |acc, (_, row)| acc.add(row[total]))?;
    if !infeasibility.is_zero() {
        return None;
    }

    // Read the solution: λ_i = p_i - q_i.
    let mut x = vec![Q::int(0); ncols];
    for (i, row) in t.iter().enumerate() {
        if basis[i] < ncols {
            x[basis[i]] = row[total];
        }
    }
    let mut lambda = Vec::with_capacity(rows.len());
    for i in 0..rows.len() {
        let mut v = x[pos[i]];
        if let Some(q) = neg[i] {
            v = v.sub(x[q])?;
        }
        lambda.push(v);
    }

    // Scale to integers by the lcm of the denominators (positive, so signs hold).
    let mut lcm: i128 = 1;
    for v in &lambda {
        let g = gcd(lcm, v.d);
        lcm = lcm.checked_mul(v.d / g)?;
    }
    lambda
        .iter()
        .map(|v| {
            let n = v.n.checked_mul(lcm / v.d)?;
            i64::try_from(n).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::{negated_goal_row, premise_row};
    use std::collections::BTreeMap;
    use tpt_mathlib_core::{Expr, Prop, Rel};

    fn v(n: &str) -> Expr {
        Expr::var(n)
    }

    #[test]
    fn finds_a_large_multiplier_the_enumeration_misses() {
        // 5x <= 25 from x <= 5 needs multiplier 5 on the premise.
        let premises = [Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(Expr::scale(5, v("x")), Rel::Le, Expr::int(25));
        let mut rows: Vec<Row> = premises.iter().map(premise_row).collect();
        rows.push(negated_goal_row(&goal).unwrap());
        let m = find_farkas_multipliers(&rows).expect("witness exists");
        assert_eq!(m, vec![5, 1]);
    }

    #[test]
    fn no_witness_for_a_non_implied_goal() {
        // x <= 5 does not imply x <= 4.
        let premises = [Prop::new(v("x"), Rel::Le, Expr::int(5))];
        let goal = Prop::new(v("x"), Rel::Le, Expr::int(4));
        let mut rows: Vec<Row> = premises.iter().map(premise_row).collect();
        rows.push(negated_goal_row(&goal).unwrap());
        assert_eq!(find_farkas_multipliers(&rows), None);
    }

    #[test]
    fn witness_satisfies_the_defining_equations() {
        let premises = [
            Prop::new(v("a"), Rel::Le, v("c")),
            Prop::new(v("b"), Rel::Le, v("d")),
            Prop::new(v("a"), Rel::Eq, v("b")),
        ];
        let goal = Prop::new(
            Expr::scale(3, Expr::add(v("a"), v("b"))),
            Rel::Le,
            Expr::scale(3, Expr::add(v("c"), v("d"))),
        );
        let mut rows: Vec<Row> = premises.iter().map(premise_row).collect();
        rows.push(negated_goal_row(&goal).unwrap());
        let m = find_farkas_multipliers(&rows).expect("witness exists");
        let mults: Vec<i128> = m.iter().map(|x| i128::from(*x)).collect();
        let (coeffs, _constant) = crate::rows::weighted_sum(&rows, &mults);
        let empty: BTreeMap<String, i128> = BTreeMap::new();
        assert_eq!(coeffs, empty);
        assert!(crate::rows::refutes(&rows, &mults));
        // Inequality rows carry non-negative multipliers.
        for (row, mu) in rows.iter().zip(&m) {
            if !row.is_eq {
                assert!(*mu >= 0);
            }
        }
    }
}
