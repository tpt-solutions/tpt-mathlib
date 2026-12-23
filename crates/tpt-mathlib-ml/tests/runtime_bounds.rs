//! The runtime side of the mapping: the tpt-ml-proven estimators must reject
//! inputs outside the bounds that the mapped `requires` clauses state, and must
//! accept inputs inside them. Without the positive cases the negative ones
//! could pass for the wrong reason.

use tpt_ml_proven_clustering::KMeans;
use tpt_ml_proven_core::{DenseView, SupervisedEstimator, UnsupervisedEstimator};
use tpt_ml_proven_decomposition::Pca;
use tpt_ml_proven_linear::{ElasticNet, Lasso, LogisticRegression, Ridge};
use tpt_ml_proven_trees::GradientBoostingRegressor;

/// 4 rows, 2 columns, with a non-degenerate shape.
const X: [f64; 8] = [0.0, 1.0, 1.0, 0.0, 2.0, 3.0, 3.0, 2.0];
const Y: [f64; 4] = [1.0, 2.0, 3.0, 4.0];
const BINARY: [f64; 4] = [0.0, 0.0, 1.0, 1.0];

fn x() -> DenseView<'static, f64> {
    DenseView::new(&X, 4, 2).unwrap()
}

#[test]
fn ridge_alpha_nonnegative() {
    let mut ok = Ridge::<f64>::new(0.5);
    assert!(SupervisedEstimator::fit(&mut ok, x(), &Y[..]).is_ok());
    let mut bad = Ridge::<f64>::new(-1.0);
    assert!(SupervisedEstimator::fit(&mut bad, x(), &Y[..]).is_err());
}

#[test]
fn elasticnet_l1_ratio_in_unit_interval_and_alpha_nonnegative() {
    let mut ok = ElasticNet::<f64>::new(0.1, 0.5);
    assert!(SupervisedEstimator::fit(&mut ok, x(), &Y[..]).is_ok());
    for (alpha, l1) in [(0.1, 1.5), (0.1, -0.1), (-1.0, 0.5)] {
        let mut bad = ElasticNet::<f64>::new(alpha, l1);
        assert!(
            SupervisedEstimator::fit(&mut bad, x(), &Y[..]).is_err(),
            "alpha={alpha} l1_ratio={l1} should be rejected"
        );
    }
}

#[test]
fn lasso_alpha_nonnegative() {
    let mut ok = Lasso::<f64>::new(0.1);
    assert!(SupervisedEstimator::fit(&mut ok, x(), &Y[..]).is_ok());
    let mut bad = Lasso::<f64>::new(-0.1);
    assert!(SupervisedEstimator::fit(&mut bad, x(), &Y[..]).is_err());
}

#[test]
fn kmeans_one_at_most_rows_clusters() {
    let mut ok = KMeans::<f64>::new(2).with_seed(1);
    assert!(UnsupervisedEstimator::fit(&mut ok, x()).is_ok());
    let mut zero = KMeans::<f64>::new(0);
    assert!(UnsupervisedEstimator::fit(&mut zero, x()).is_err());
    let mut too_many = KMeans::<f64>::new(5);
    assert!(UnsupervisedEstimator::fit(&mut too_many, x()).is_err());
}

#[test]
fn pca_components_bounded_by_rows_and_cols() {
    let mut ok = Pca::<f64>::new(1);
    assert!(UnsupervisedEstimator::fit(&mut ok, x()).is_ok());
    for n in [0usize, 3] {
        // 0 violates components_positive; 3 exceeds the 2 columns.
        let mut bad = Pca::<f64>::new(n);
        assert!(UnsupervisedEstimator::fit(&mut bad, x()).is_err(), "n={n}");
    }
    // One row violates rows_min (>= 2).
    let one_row = DenseView::new(&X[..2], 1, 2).unwrap();
    let mut bad = Pca::<f64>::new(1);
    assert!(UnsupervisedEstimator::fit(&mut bad, one_row).is_err());
}

#[test]
fn logistic_c_positive() {
    let mut ok = LogisticRegression::<f64>::new(1.0);
    assert!(SupervisedEstimator::fit(&mut ok, x(), &BINARY[..]).is_ok());
    for c in [0.0, -1.0] {
        let mut bad = LogisticRegression::<f64>::new(c);
        assert!(
            SupervisedEstimator::fit(&mut bad, x(), &BINARY[..]).is_err(),
            "C={c}"
        );
    }
}

#[test]
fn gbm_learning_rate_in_unit_interval_and_estimators_positive() {
    let mut ok = GradientBoostingRegressor::new(3, 2).with_learning_rate(0.1);
    assert!(SupervisedEstimator::fit(&mut ok, x(), &Y[..]).is_ok());
    for lr in [0.0, 1.5, -0.2] {
        let mut bad = GradientBoostingRegressor::new(3, 2).with_learning_rate(lr);
        assert!(
            SupervisedEstimator::fit(&mut bad, x(), &Y[..]).is_err(),
            "lr={lr}"
        );
    }
    let mut no_rounds = GradientBoostingRegressor::new(0, 2);
    assert!(SupervisedEstimator::fit(&mut no_rounds, x(), &Y[..]).is_err());
}
