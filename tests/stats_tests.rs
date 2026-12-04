use std::time::Duration;

use farsype::stats::Stats;

#[test]
fn wpm_cpm_and_accuracy_after_a_test() {
    let mut stats = Stats::default();
    for _ in 0..45 {
        stats.record_keystroke(true);
    }
    for _ in 0..5 {
        stats.record_keystroke(false);
    }
    stats.finalize(Duration::from_secs(30));

    assert_eq!(stats.total_keystrokes, 50);
    assert_eq!(stats.correct_keystrokes, 45);
    assert!((stats.accuracy() - 0.9).abs() < 1e-9);
    assert!((stats.cpm() - 90.0).abs() < 1e-9);
    assert!((stats.wpm() - 18.0).abs() < 1e-9);
}

#[test]
fn stats_with_zero_elapsed_time_do_not_panic() {
    let mut stats = Stats::default();
    stats.record_keystroke(true);
    stats.finalize(Duration::from_secs(0));
    assert_eq!(stats.cpm(), 0.0);
    assert_eq!(stats.wpm(), 0.0);
}
