# Pattern adoption

ID3 tag parser: byte-level parse into typed frames, property-tested.

| Pattern | Status | Evidence |
|---|---|---|
| T1 | adopted | src/tag.rs:618 (parse() -> Result<Tag, Id3Error>; frame-level parse at src/tag.rs:89) |
| P64 | adopted | src/tag.rs:954 and src/synchsafe.rs:199 (proptest over arbitrary frame bodies and synchsafe integers; regressions in proptest-regressions) |
