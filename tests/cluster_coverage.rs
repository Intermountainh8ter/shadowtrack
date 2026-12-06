use shadowtrack::cluster_coverage::{run, wilson};

#[test]
fn wilson_brackets_point_estimate() {
    let (lo, hi) = wilson(90, 100);
    assert!(lo < 0.9 && 0.9 < hi && lo > 0.0 && hi < 1.0);
}

#[test]
fn deterministic_and_in_unit_range() {
    let a = run(&[100], 10, 0.9, 0.3, 20, 20, 7);
    let b = run(&[100], 10, 0.9, 0.3, 20, 20, 7);
    assert_eq!(a[0].1.pair_bootstrap, b[0].1.pair_bootstrap);
    assert!((0.0..=1.0).contains(&a[0].1.cluster_bootstrap));
}

#[test]
fn near_independent_tasks_cover_near_nominal() {
    let c = run(&[500], 10, 0.9, 0.001, 200, 100, 3)[0].1;
    assert!(c.wilson > 0.88);
}
