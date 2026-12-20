#![no_main]

use libfuzzer_sys::fuzz_target;
use sorocharge_mpp::fuzzing::decode_credential_and_charge_request;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = std::hint::black_box(decode_credential_and_charge_request(s));
    }
});
