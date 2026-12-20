# Interview script (discovery)

**Goal:** learn whether the pain of "cannot prove who did what" exists and gets
paid for at companies that already run API flows. **This is not a demo and not
a pitch.** 25-30 minutes. Record literal quotes, not summaries.

**Rules**

- Never mention the product before block 5.
- Never mention price; ask about the buying process, not about figures.
- If asked "what do you do?", answer in one sentence: "I help make decisions
  about API calls stay in signed, third-party-verifiable evidence", and keep
  asking.
- One question at a time. The 5-second silence is a tool.

## Block 0 - Context (2 min)

1. "In one sentence: what does your team do, and which API-backed systems do
   you touch daily?"
2. "What is your role when someone has to decide about an access or an
   integration?"

## Block 1 - Current state (8 min)

3. "When an agent or a service decides something about a call (approve,
   reject, escalate), where does that decision get recorded today?"
4. "Who can read that record? Who can change or delete it?"
5. "If I asked you tomorrow for the evidence of a decision from 6 months ago,
   how long would it take, and how much do you trust it?"
6. "Do you centralize logs? Do you sign anything? Who owns the keys?"

## Block 2 - Pain (8 min)

7. "Tell me about the last time you had to prove something to an auditor, a
   customer or an internal tribunal. What was the hardest part?"
8. "What do you do today when the person who operated the system is suspected
   of having touched the record?"
9. "Has a late or incomplete record ever cost you something? Fines, disputes,
   incidents?"
10. "What can you NOT prove today even if you wanted to?"

## Block 3 - Trust and third parties (5 min)

11. "If the record is signed by your own server, is that enough for a third
    party? Why or why not?"
12. "Do you use timestamp authorities, notaries, or any external
    proof-of-existence service?"

## Block 4 - Buying (5 min)

13. "Who else would have to agree to buy something like this? Compliance,
    security, platform, legal?"
14. "How do you buy audit or security tooling today? Annual budget, per
    project?"
15. "What would be an obvious yes for you, and an obvious no?"

## Block 5 - Close (2 min)

16. "If I showed you something that does X (one sentence, no names), who else
    besides you should see it?"
17. "Can I write to you in 3 weeks with what I learned from these
    conversations?"

## What to listen for

- Buying signal: mentions fines, disputes, auditors or customers asking for
  evidence; already pays for logging or compliance.
- Anti-signal: "everything is in Splunk and nobody touches it", with no
  external pressure.
- Capture literally: what ONE evidence incident costs them today.
