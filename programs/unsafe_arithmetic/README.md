# 04 — Unsafe arithmetic

## Summary
**Bug class:** Unsafe arithmetic  
**Impact:** Overflow / underflow breaks accounting

This example contrasts a deliberately **vulnerable** instruction with a **secure** version that enforces the correct invariants.

---

## Exploit steps (vulnerable instruction)

1. Attacker prepares the required accounts (often reusing victim-owned or arbitrary accounts).
2. Attacker calls `vulnerable_deposit / vulnerable_withdraw`.
3. Because the program does not enforce `checked math and balance checks`, the call succeeds.
4. State or funds are mutated in a way the attacker was not authorized to perform.

**Why this works:** On Solana, *accounts are user-provided inputs*. Without explicit checks, the program trusts relationships and authorities that were never proven.

---

## Secure version (why the fix works)

The `secure_deposit / secure_withdraw` instruction fixes the issue by:

- Enforcing `checked math and balance checks`
- Validating `numeric invariants`
- Rejecting the transaction early if invariants are violated

This restores the invariant:

> **Balances never wrap or go negative**

---

## Key takeaway

> Unchecked math is a silent footgun

If you remember only one thing from this example, remember this.
