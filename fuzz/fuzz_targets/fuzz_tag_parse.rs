#![no_main]

use id3_core::Tag;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Bound input so frame-decode paths stay fast.
    let data = &data[..data.len().min(65536)];

    // Arbitrary tag bytes must parse-or-Err, never panic: header, unsynchronisation,
    // frame ids and sizes, text/binary frame bodies.
    if let Ok(tag) = Tag::parse(data) {
        std::hint::black_box(&tag);
    }
});
