//! Exercise truly separate processes, not just an in-memory round trip.
use std::fs;
use std::process::Command;

#[test]
fn cold_process_replay_and_refusal() {
    let path = std::env::temp_dir().join(format!(
        "continuum-r01-{}-{}.ledger",
        std::process::id(),
        "synthetic"
    ));
    let exe = env!("CARGO_BIN_EXE_continuum");
    let demo = Command::new(exe)
        .arg("demo")
        .arg(&path)
        .output()
        .expect("spawn demo");
    assert!(
        demo.status.success(),
        "demo: {}",
        String::from_utf8_lossy(&demo.stderr)
    );

    let replay = Command::new(exe)
        .arg("verify")
        .arg(&path)
        .output()
        .expect("spawn verification");
    assert!(
        replay.status.success(),
        "verify: {}",
        String::from_utf8_lossy(&replay.stderr)
    );
    assert!(String::from_utf8_lossy(&replay.stdout).contains("verified 3 synthetic records"));

    // A previous file must not be silently overwritten.
    assert!(!Command::new(exe)
        .arg("demo")
        .arg(&path)
        .status()
        .expect("spawn second demo")
        .success());

    let mut bytes = fs::read(&path).expect("read synthetic fixture");
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    fs::write(&path, bytes).expect("write mutated fixture");
    assert!(!Command::new(exe)
        .arg("verify")
        .arg(&path)
        .status()
        .expect("spawn corrupted verification")
        .success());
    fs::remove_file(&path).expect("cleanup");
}
