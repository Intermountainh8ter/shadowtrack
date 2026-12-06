use shadowtrack::noise_share::run;

#[test]
fn deterministic_and_in_unit_range() {
    let a = run(500, 20, 0.05, 0.02, &[0.0, 0.1], 50, 7);
    let b = run(500, 20, 0.05, 0.02, &[0.0, 0.1], 50, 7);
    assert_eq!(a.0.share, b.0.share);
    assert!((0.0..=1.0).contains(&a.0.share));
    assert!(a.0.ci_lo <= a.0.share && a.0.share <= a.0.ci_hi);
}

#[test]
fn zero_difference_is_all_noise_and_share_falls_with_diff() {
    let (_, sw) = run(2000, 40, 0.05, 0.02, &[0.0, 0.05, 0.3], 50, 3);
    assert!(sw[0].share > 0.95);
    assert!(sw[0].share > sw[1].share && sw[1].share > sw[2].share);
}

#[test]
fn zero_flip_zero_diff_is_zero() {
    let (m, _) = run(100, 5, 0.0, 0.0, &[], 10, 1);
    assert_eq!(m.pair_disagreement, 0.0);
    assert_eq!(m.share, 0.0);
}
