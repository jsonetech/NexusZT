// SPDX-License-Identifier: Apache-2.0
//! Phase I — Invariant I3 exhaustive truth-table proof for `nx-perm`.
//!
//! Proves formally over the complete finite domain:
//! `(Mode, DefaultPolicy, has_allow_rule, has_deny_rule, requested_action)`
//! that adding a matching `Action::Deny` rule is STRICTLY DENY-MONOTONIC:
//! it can never flip a decision away from `Action::Deny` to `Allow` or `Ask`,
//! even under `Mode::Bypass`.

use std::collections::BTreeMap;

use nx_perm::{Action, DefaultPolicy, Mode, ModeEvaluator, Rule};

#[test]
fn i3_exhaustive_deny_monotonicity_truth_table() {
    let modes = [Mode::Normal, Mode::Strict, Mode::Bypass];
    let defaults = [DefaultPolicy::Deny, DefaultPolicy::Ask, DefaultPolicy::Allow];
    let actions = [Action::Allow, Action::Ask, Action::Deny];
    let ctx = BTreeMap::new();
    let subject = "tool:Bash";

    let mut checked = 0usize;
    for mode in modes {
        for default_policy in defaults {
            for has_allow in [false, true] {
                for req_action in actions {
                    // Baseline evaluator without matching deny rule.
                    let mut without_deny = ModeEvaluator::new();
                    without_deny.set_mode(mode);
                    without_deny.set_default_policy(default_policy);
                    if has_allow {
                        without_deny.add_rule(Rule::new(
                            "allow-high",
                            0,
                            Action::Allow,
                            subject,
                            BTreeMap::new(),
                            "high-priority allow rule",
                        ));
                    }
                    let d_before = without_deny.evaluate(subject, req_action, &ctx);

                    // Same evaluator + a matching deny rule (lower priority number = 999
                    // to also prove stage-1 deny beats priority-0 allow).
                    let mut with_deny = ModeEvaluator::new();
                    with_deny.set_mode(mode);
                    with_deny.set_default_policy(default_policy);
                    if has_allow {
                        with_deny.add_rule(Rule::new(
                            "allow-high",
                            0,
                            Action::Allow,
                            subject,
                            BTreeMap::new(),
                            "high-priority allow rule",
                        ));
                    }
                    with_deny.add_rule(Rule::new(
                        "deny-rule",
                        999,
                        Action::Deny,
                        subject,
                        BTreeMap::new(),
                        "deny must always win",
                    ));
                    let d_after = with_deny.evaluate(subject, req_action, &ctx);

                    // Strict invariant I3: with a matching Deny rule, decision MUST be Deny
                    // regardless of mode (including Mode::Bypass), default policy, or allow priority.
                    assert_eq!(
                        d_after.action,
                        Action::Deny,
                        "I3 violated: mode={mode:?} default={default_policy:?} has_allow={has_allow} req={req_action:?} before={:?} after={:?}",
                        d_before.action,
                        d_after.action
                    );

                    // Monotonicity: if already Deny before, it stays Deny after.
                    if d_before.action == Action::Deny {
                        assert_eq!(d_after.action, Action::Deny);
                    }
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 3 * 3 * 2 * 3, "must exhaust all 54 state combinations");
}
