use btree_lab::{classify, score, Signal};
#[test]
fn fixture_decisions() {
    let signal = Signal { demand: 78, capacity: 78, latency: 13, risk: 7, weight: 10 };
    assert_eq!(score(signal), 187);
    assert_eq!(classify(signal), "accept");
    let signal = Signal { demand: 66, capacity: 80, latency: 23, risk: 20, weight: 13 };
    assert_eq!(score(signal), 89);
    assert_eq!(classify(signal), "review");
    let signal = Signal { demand: 82, capacity: 101, latency: 17, risk: 22, weight: 4 };
    assert_eq!(score(signal), 134);
    assert_eq!(classify(signal), "review");
}
