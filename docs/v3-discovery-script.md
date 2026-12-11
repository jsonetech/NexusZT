# V3 Customer Discovery & Falsation Script

**Target Hypothesis:** Verifiable cryptographic audit of coding-agent decisions and operations is a budgeted pain point for engineering/security teams, not a nice-to-have.

---

## 1. Screening Gate (disqualify fast)

Ask these three questions first. If all three are not **Yes**, the interviewee is not the buyer — end the interview politely:

1. Does your team use coding agents on code that ships to production?
2. Who is accountable if an auditor asks why an agent performed a specific action?
3. Do you hold governance or security approval responsibility over developer tooling?

---

## 2. Past Behavior (never hypotheticals)

1. Tell me about the last time an AI coding agent did something it shouldn't have. What happened?
2. How did you find out, and how long did it take?
3. What did you change afterward so it wouldn't happen again?
4. The last time someone asked for evidence of an agent's action, what did you hand over, and how long did it take to produce?
5. What do you use today for that? Logs? Nothing? IDE chat transcripts?

---

## 3. Buyer vs. User Conflict Probe

The **security lead** buys risk reduction; the **developer** experiences workflow friction. Probe whether `Ask` prompts get bypassed:

1. Who decides to adopt the tool vs. who uses it daily?
2. What happened the last time security rolled out a tool that added friction to the developer loop?

---

## 4. Van Westendorp Price Sensitivity (annual team license, not per-seat)

1. At what annual price would this feel like a bargain?
2. At what price would it feel expensive, yet you would still buy it?
3. At what price would it be too expensive to buy?
4. At what price would it feel so cheap that you would doubt its quality?

---

## 5. Commitment Test (the only signal that counts)

1. Will you introduce me to your security lead?
2. Will you run a 2-week shadow-mode pilot (`Observe`) on a real repository?
3. Will you sign a non-binding Letter of Intent (LOI) subject to budget approval?

---

## 6. Falsation Criteria

| Observed Signal | Verdict | Next Action |
|---|---|---|
| "We trust our developers" / "We've never had an incident" | **Kill** | Do not pivot — invalidate this segment |
| "IDE chat logs / prompts are enough" | **Kill** | Do not build compliance reporting for this buyer |
| ≥ 7/10 recognize pain AND ≥ 3 would pay AND ≥ 2 shadow pilots | **Validated** | Proceed to pilot execution |
| Recognize pain, 0 budget, 0 pilot commitment | **Marginal** | Re-segment buyer (e.g., regulated fintech/healthcare) |
