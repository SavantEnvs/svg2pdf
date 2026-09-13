// Reconstructed from the mayhemheroes fork at the fuzzed snapshot (FR
// 66e8566f43f632d368c18c30a840223eddb58573, fuzz/fuzz_targets/convert_str.rs):
// the v2 mayhem branch's harness targets a NEWER svg2pdf API
// (usvg::Tree::from_str + svg2pdf::to_pdf) that does not exist at this
// backport's UPSTREAM commit. This is the harness that actually found the bug.
#![no_main]

use libfuzzer_sys::fuzz_target;
use svg2pdf::convert_str;
use svg2pdf::Options;

fuzz_target!(|data: &[u8]| {
    let svg = String::from_utf8_lossy(data);
    let options = Options::default();
    let _ = convert_str(&svg, options);
});
