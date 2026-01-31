# 01 — Missing signer / authority

## Summary
**Bug class:** Missing signer / authority  
**Impact:** Unauthorized admin takeover

This example contrasts a deliberately **vulnerable** instruction with a **secure** version that enforces the correct invariants.

---

## Exploit steps (vulnerable instruction)

1. Attacker prepares the required accounts (often reusing victim-owned or arbitrary accounts).
2. Attacker calls `vulnerable_set_admin`.
3. Because the program does not enforce `a signer requirement and stored authority equality`, the call succeeds.
4. State or funds are mutated in a way the attacker was not authorized to perform.

**Why this works:** On Solana, *accounts are user-provided inputs*. Without explicit checks, the program trusts relationships and authorities that were never proven.

---

## Secure version (why the fix works)

The `secure_set_admin` instruction fixes the issue by:

- Enforcing `a signer requirement and stored authority equality`
- Validating `the caller must be the stored admin`
- Rejecting the transaction early if invariants are violated

This restores the invariant:

> **Only the stored admin can update admin**

---

## Key takeaway

> A pubkey in accounts is not proof of authorization

If you remember only one thing from this example, remember this.
