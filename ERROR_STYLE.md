# Error Code Style Guide

- One enum per program
- Errors describe violated invariants
- Names start with the invariant being broken

Example:
- `InvalidAdmin`
- `InvalidPositionOwner`
- `ConstraintTokenMint`

Clear errors = easier audits.
