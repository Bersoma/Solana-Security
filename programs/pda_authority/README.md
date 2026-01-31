# 03 — Bad PDA authority

## Summary
**Bug class:** Bad PDA authority validation  
**Impact:** Any signer acts as authority

This example contrasts a deliberately **vulnerable** instruction with a **secure** version that enforces the correct invariants.

---

## Exploit steps (vulnerable instruction)

1. Attacker prepares the required accounts (often reusing victim-owned or arbitrary accounts).
2. Attacker calls `vulnerable_set_value`.
3. Because the program does not enforce `PDA seeds + bump enforcement`, the call succeeds.
4. State or funds are mutated in a way the attacker was not authorized to perform.

**Why this works:** On Solana, *accounts are user-provided inputs*. Without explicit checks, the program trusts relationships and authorities that were never proven.

---

## Secure version (why the fix works)

The `secure_set_value` instruction fixes the issue by:

- Enforcing `PDA seeds + bump enforcement`
- Validating `program-derived authority`
- Rejecting the transaction early if invariants are violated

This restores the invariant:

> **Only the program’s PDA can act as authority**

---

## Key takeaway

> Signer ≠ authority

If you remember only one thing from this example, remember this.
