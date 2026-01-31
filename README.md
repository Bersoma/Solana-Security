# Solana Security by Contrast (Anchor)

![Anchor](https://img.shields.io/badge/Anchor-0.29.x-blue)
![Solana](https://img.shields.io/badge/Solana-Programs-purple)
![License](https://img.shields.io/badge/License-MIT-green)

An educational repository demonstrating **real Solana security vulnerabilities** by contrasting
**broken instructions** with **secure alternatives** written in **Anchor**.

> Focus: clarity, correctness, and practical security intuition.

---

## Table of Contents
- [Quickstart](#quickstart)
- [Examples](#examples)
- [Security Patterns](#security-patterns)
- [Why Anchor Is Not Enough](#why-anchor-is-not-enough)

---

## Quickstart

```bash
anchor test
```

---

## Examples

| # | Program | Vulnerability | Core Lesson |
|---|--------|---------------|-------------|
| 01 | missing_signer | Missing signer / authority | Pubkey ≠ permission |
| 02 | account_relationship | Missing account linkage | Always validate relationships |
| 03 | pda_authority | Bad PDA validation | Signer ≠ authority |
| 04 | unsafe_arithmetic | Overflow / underflow | Enforce numeric invariants |
| 05 | cpi_confused_deputy | CPI confused deputy | Verify CPI invariants |

---

## Security Patterns
See the deep dive: [`deep-dive/SECURITY_PATTERNS.md`](deep-dive/SECURITY_PATTERNS.md)

---

## Why Anchor Is Not Enough

Anchor:
- reduces boilerplate ✅
- makes constraints readable ✅

Anchor does **not**:
- infer business logic invariants
- validate cross-account relationships automatically
- prevent logic bugs

Security still requires *intentional reasoning*.
