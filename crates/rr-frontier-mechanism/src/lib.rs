#![forbid(unsafe_code)]
use rr_types::{Proposal, RecoveryAction};
pub const SOURCE_REVISION: &str = "8449140d1fef6be67660baff49eb4f68dead0782";
pub fn realize(mut ps: Vec<Proposal>, sample: f64) -> Proposal {
    let mut e: Vec<_> = ps.drain(..).filter(|p| p.eligible).collect();
    let mass: f64 = e.iter().map(|p| p.probability).sum();
    if e.is_empty() || mass <= 0. {
        return Proposal {
            action: RecoveryAction::Abstain,
            step_id: None,
            probability: 1.,
            eligible: true,
            reason: "no eligible proposal".into(),
        };
    }
    for p in &mut e {
        p.probability /= mass
    }
    let mut c = 0.;
    for p in e {
        c += p.probability;
        if sample.clamp(0., 0.999_999) < c {
            return verify_and_repair(p);
        }
    }
    Proposal {
        action: RecoveryAction::Abstain,
        step_id: None,
        probability: 1.,
        eligible: true,
        reason: "sampling boundary abstention".into(),
    }
}
fn verify_and_repair(mut p: Proposal) -> Proposal {
    if p.action == RecoveryAction::ResumeAt && p.step_id.is_none() {
        p.action = RecoveryAction::VerifyFirst;
        p.reason = "bounded verifier repaired missing resume target".into()
    }
    p
}
#[cfg(test)]
mod tests {
    #[test]
    fn repairs() {
        let p = rr_types::Proposal {
            action: rr_types::RecoveryAction::ResumeAt,
            step_id: None,
            probability: 1.,
            eligible: true,
            reason: String::new(),
        };
        assert_eq!(
            super::realize(vec![p], 0.2).action,
            rr_types::RecoveryAction::VerifyFirst
        )
    }

    #[test]
    fn ineligible_resume_mass_is_removed_before_abstention_sampling() {
        let proposals = vec![
            rr_types::Proposal {
                action: rr_types::RecoveryAction::ResumeAt,
                step_id: None,
                probability: 0.62,
                eligible: false,
                reason: "no safe frontier".into(),
            },
            rr_types::Proposal {
                action: rr_types::RecoveryAction::VerifyFirst,
                step_id: None,
                probability: 0.28,
                eligible: false,
                reason: "no safe frontier".into(),
            },
            rr_types::Proposal {
                action: rr_types::RecoveryAction::Abstain,
                step_id: None,
                probability: 0.10,
                eligible: true,
                reason: "preserve accepted work".into(),
            },
        ];

        for sample in [0.0, 0.31, 0.999_999] {
            let realized = super::realize(proposals.clone(), sample);
            assert_eq!(realized.action, rr_types::RecoveryAction::Abstain);
            assert_eq!(realized.probability, 1.0);
        }
    }
}
