# 05 — CPI confused deputy

## Summary
**Bug class:** CPI confused deputy  
**Impact:** Program signs a malicious CPI

This example contrasts a deliberately **vulnerable** instruction with a **secure** version that enforces the correct invariants.

---

## Exploit steps (vulnerable instruction)

1. Attacker prepares the required accounts (often reusing victim-owned or arbitrary accounts).
2. Attacker calls `vulnerable_payout`.
3. Because the program does not enforce `token program id, mint, authority constraints`, the call succeeds.
4. State or funds are mutated in a way the attacker was not authorized to perform.

**Why this works:** On Solana, *accounts are user-provided inputs*. Without explicit checks, the program trusts relationships and authorities that were never proven.

---

## Secure version (why the fix works)

The `secure_payout` instruction fixes the issue by:

- Enforcing `token program id, mint, authority constraints`
- Validating `token invariants`
- Rejecting the transaction early if invariants are violated

This restores the invariant:

> **CPI only occurs under correct token invariants**

---

## Key takeaway

> CPI safety is about invariant enforcement

If you remember only one thing from this example, remember this.
