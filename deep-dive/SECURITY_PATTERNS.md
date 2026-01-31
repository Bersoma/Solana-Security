# Solana Security Patterns by Contrast (Anchor)

This guide accompanies the example programs in this repository. The theme is simple:

> **Accounts are user-provided inputs. Treat them as untrusted.**
>
> Anchor reduces boilerplate, but it **does not automatically make a program safe**.

Each section links to a small program containing a deliberately broken instruction and a secure alternative.

---

## 01 — Missing signer / missing authority (`missing_signer`)

**Bug:** The program accepts an `admin` account but does **not** require it to sign or match the stored `state.admin`.

**Exploit:** Any attacker can call the instruction and replace the admin.

**Fix:** Require `admin: Signer` and check `state.admin == admin.key()` (or encode this with Anchor constraints).

---

## 02 — Missing account relationship checks (`account_relationship`)

**Bug:** A withdrawal instruction accepts a `position` and a `pool` but does not verify that:
- `position.owner == user.key()`
- `position.pool == pool.key()`

**Exploit:** Attacker passes the victim’s `position` while using their own signer; the program withdraws using the victim’s accounting.

**Fix:** Validate “belongs-to” relationships. In Anchor, enforce via constraints and/or explicit checks in the handler.

---

## 03 — Bad PDA authority validation (`pda_authority`)

**Bug:** The instruction checks only `authority.is_signer`. That proves the caller signed, but not that they are the *expected authority*.

**Exploit:** Any signer can pass themselves as authority and update config.

**Fix:** Enforce PDA address with `seeds` + `bump` constraints. The program derives the expected PDA and compares it.

---

## 04 — Unsafe arithmetic (`unsafe_arithmetic`)

**Bug:** Using unchecked addition/subtraction can cause overflow/underflow, breaking invariants like:
- `total_deposits` should never exceed a `u64` max
- withdrawals should not make balances negative (wrap-around)

**Exploit:** Edge-case inputs can wrap counters and allow impossible balances.

**Fix:** Use `checked_add`, `checked_sub`, and validate invariants before and after state mutation.

---

## 05 — CPI confused deputy (`cpi_confused_deputy`)

**Bug:** CPI transfers are only safe if you enforce the *invariants of the accounts you pass*:
- correct token program id
- correct mint for token accounts
- correct authority for vault
- destination owned by intended recipient

**Exploit:** Attacker supplies token accounts (or even a program id) that violate invariants, causing funds to move incorrectly.

**Fix:** Use Anchor constraints (`token::mint`, `token::authority`, `address = spl_token::ID`) plus explicit checks where needed.

---

## General checklist (useful when reviewing any instruction)

- **Signer checks:** if an action requires user approval, require a signer and verify it’s the right one.
- **Account relationships:** verify “belongs-to” links across all accounts used together.
- **PDA validation:** don’t accept “authority” as an arbitrary signer; enforce PDA seeds/bump.
- **Arithmetic:** use checked math; assert invariants.
- **CPI:** verify program id and token/account invariants before invoking.

