# Changelog

## 0.2.0

- A blocked action now records its lessons; before, only successful actions did.
- A NaN or negative budget or cost blocks the action.
- Very large XP no longer panics.
- `use_pathway` refuses paths longer than 32 (it now returns `bool`), so a saved tree loads again.
- README examples compile.
