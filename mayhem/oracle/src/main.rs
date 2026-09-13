// mayhem/oracle — PATCH-grade behavioral oracle for this backport.
//
// At this UPSTREAM commit the repo ships no assertion-based test suite (the only
// inline `#[cfg(test)]` in src/lib.rs just converts tests/*.svg and writes the
// output to disk without comparing it to anything — a no-op patch would still
// pass it). This binary instead does a known-input -> known-output check: convert
// a fixed SVG with fixed Options and byte-compare the PDF against a committed
// golden fixture, plus a known-bad input that must be rejected.
//
// Run with GEN_GOLDEN=1 to (re)generate golden.pdf from the current build.
use svg2pdf::{convert_str, Options};

const KNOWN_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="#ff0000"/></svg>"##;
const KNOWN_BAD_SVG: &str = "not an svg document at all {{{";

fn main() {
    let mut options = Options::default();
    options.dpi = 72.0;
    let buf = convert_str(KNOWN_SVG, options)
        .expect("known-good SVG must convert successfully");

    if std::env::var_os("GEN_GOLDEN").is_some() {
        use std::io::Write;
        std::io::stdout().write_all(&buf).expect("write golden to stdout");
        return;
    }

    let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/golden.pdf");
    let golden = std::fs::read(golden_path)
        .unwrap_or_else(|e| panic!("cannot read golden fixture {golden_path}: {e}"));
    if buf != golden {
        eprintln!(
            "oracle: MISMATCH — got {} bytes, expected {} bytes (golden fixture {golden_path})",
            buf.len(),
            golden.len()
        );
        std::process::exit(1);
    }

    // Known-bad input must be rejected, not silently converted to some other output.
    if convert_str(KNOWN_BAD_SVG, Options::default()).is_ok() {
        eprintln!("oracle: malformed input was unexpectedly accepted");
        std::process::exit(1);
    }

    println!(
        "oracle: OK — known-input -> known-output match ({} bytes) and malformed input rejected",
        buf.len()
    );
}
