#![no_main]

use css_auy::audit::{AuditPolicy, file};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(css) = core::str::from_utf8(data) else {
        return;
    };
    let policy = AuditPolicy::default();
    let first = file(css, &policy);
    let second = file(css, &policy);
    assert_eq!(first, second, "audit::file deve ser determinístico");
});
