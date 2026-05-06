use btree_lab::domain_review::{review_lane, review_score, DomainCase};

#[test]
fn domain_review_case_is_stable() {
    let case = DomainCase { signal: 68, slack: 32, drag: 8, confidence: 77 };
    assert_eq!(review_score(case), 221);
    assert_eq!(review_lane(case), "ship");
}
