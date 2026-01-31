# 02 — Account relationship validation

## Summary
**Bug class:** Account relationship validation  
**Impact:** Withdraw using someone else’s position

This example contrasts a deliberately **vulnerable** instruction with a **secure** version that enforces the correct invariants.

---

## Exploit steps (vulnerable instruction)

1. Attacker prepares the required accounts (often reusing victim-owned or arbitrary accounts).
2. Attacker calls `vulnerable_withdraw`.
3. Because the program does not enforce `position.owner / position.pool checks`, the call succeeds.
4. State or funds are mutated in a way the attacker was not authorized to perform.

**Why this works:** On Solana, *accounts are user-provided inputs*. Without explicit checks, the program trusts relationships and authorities that were never proven.

---

## Secure version (why the fix works)

The `secure_withdraw` instruction fixes the issue by:

- Enforcing `position.owner / position.pool checks`
- Validating `belongs-to relationships between accounts`
- Rejecting the transaction early if invariants are violated

This restores the invariant:

> **A position can only be used by its owner for its pool**

---

## Key takeaway

> Always validate how accounts relate to each other

If you remember only one thing from this example, remember this.
